#![cfg_attr(not(target_os = "android"), allow(dead_code))]

//! Play on a TV: the app on a TV (a Fire TV Stick or an Android TV) is found by phones on
//! the same network, and a phone hands it the queue. The TV plays the music itself, and
//! the phone becomes its remote, like a speaker you "connect" to.
//!
//! Finding it: a phone sends [`ASK`] to everyone on the network (UDP broadcast, on
//! [`DISCOVERY_PORT`]), and each TV answers with its name and control port.
//!
//! Controlling it: a TCP connection to the TV, carrying one JSON object a line both ways:
//! [`Cmd`]s to the TV, and the TV's [`State`] back whenever it changes.
//!
//! No server: it works on a home network only, and anyone on that network can play on the
//! TV, as with a Cast or AirPlay speaker. A phone can also sign the TV in to its YouTube
//! account ([`Cmd::Account`]): a sign-in made on the phone for the TV alone, sent over the
//! same connection, so a guest's phone plays from the guest's account.

use std::io::{BufRead, BufReader, ErrorKind, Read as _, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver as Inbox, Sender, unbounded};
use serde::{Deserialize, Serialize};

use crate::model::{Target, Track};

pub const DISCOVERY_PORT: u16 = 26541;
pub const CONTROL_PORT: u16 = 26542;
/// What a phone looking for TVs sends.
const ASK: &[u8] = b"ytm-rs tv?";
/// Marks a TV's answer as one of ours.
const APP: &str = "ytm-rs-tv";
/// Raised when the commands change in a way an older TV wouldn't understand.
const VERSION: u32 = 1;
/// How long a phone listens for answers.
const SCAN: Duration = Duration::from_millis(2500);
/// A line longer than this isn't ours: a queue of a few thousand songs fits.
const MAX_LINE: usize = 16 << 20;

pub type Wake = Arc<dyn Fn() + Send + Sync>;

/// What the phone asks the TV to do: the app's own play actions, carried over.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Cmd {
    /// Who's connecting, sent first: `id` is the same for a phone every time.
    Hello { name: String, id: String },
    /// Sign the TV in with this phone's account: the cookies of a sign-in made for it.
    Account { cookie: String },
    /// These songs, from `index`, `at` seconds in.
    Play {
        tracks: Vec<Track>,
        index: usize,
        #[serde(default)]
        at: f32,
    },
    Shuffle { tracks: Vec<Track> },
    Collection { target: Target, shuffle: bool },
    QueueCollection { target: Target, next: bool },
    /// A card: a song starts its radio, the rest opens on the TV.
    Open { target: Target },
    Radio { track: Track },
    Mix { track: Track, list: String },
    PlayNext { track: Track },
    Enqueue { track: Track },
    Jump { index: usize },
    Remove { index: usize },
    Toggle,
    Skip,
    Prev,
    Seek { at: f32 },
    /// 0.0–1.0.
    Volume { volume: f32 },
    /// A key of the phone's remote, pressed on the TV.
    Press { key: RemoteKey },
    /// What's typed on the phone, for the TV's search: all of it, each time it changes;
    /// `go` searches it.
    Type {
        text: String,
        #[serde(default)]
        go: bool,
    },
}

/// The phone's remote: the TV remote's arrows, OK, Back and Home.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemoteKey {
    Up,
    Down,
    Left,
    Right,
    Ok,
    Back,
    Home,
}

/// One song of the TV's queue, as the phone lists it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Song {
    pub title: String,
    pub artist: String,
}

/// What the TV is playing, told to every phone on it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub name: String,
    pub title: String,
    pub artist: String,
    pub cover: Option<String>,
    pub playing: bool,
    pub buffering: bool,
    /// Seconds.
    pub position: f32,
    pub duration: f32,
    pub volume: f32,
    pub queue: Vec<Song>,
    /// The song playing, in `queue`.
    pub index: Option<usize>,
    /// The phone whose account the TV is signed in with: its [`Cmd::Hello`] id.
    #[serde(default)]
    pub account: Option<String>,
}

impl State {
    /// Where the song is now, `since` after this state was told.
    pub fn position_after(&self, since: Duration) -> f32 {
        let moved = if self.playing && !self.buffering { since.as_secs_f32() } else { 0.0 };
        let at = self.position + moved;
        if self.duration > 0.0 { at.min(self.duration) } else { at }
    }
}

/// A TV's answer to [`ASK`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Hello {
    app: String,
    version: u32,
    name: String,
    port: u16,
}

/// A TV found on the network.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub name: String,
    pub addr: SocketAddr,
}

fn line<T: Serialize>(value: &T) -> Vec<u8> {
    let mut out = serde_json::to_vec(value).unwrap_or_default();
    out.push(b'\n');
    out
}

/// This device's address on the local network: the one it would reach the internet from
/// (nothing is sent for that).
pub fn local_ip() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(8, 8, 8, 8), 80)).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) if !ip.is_unspecified() && !ip.is_loopback() => Some(ip),
        _ => None,
    }
}

/// Where a broadcast goes: everywhere, and this network's own broadcast address, which
/// some routers pass when they drop the first (taking the network to be a /24, as home
/// networks nearly always are).
fn broadcasts(local: Option<Ipv4Addr>) -> Vec<Ipv4Addr> {
    let mut out = vec![Ipv4Addr::BROADCAST];
    if let Some(ip) = local {
        let [a, b, c, _] = ip.octets();
        out.push(Ipv4Addr::new(a, b, c, 255));
    }
    out
}

/// A typed address: an IP, with the control port unless one is given.
pub fn parse_addr(text: &str) -> Option<SocketAddr> {
    let text = text.trim();
    if let Ok(addr) = text.parse::<SocketAddr>() {
        return Some(addr);
    }
    text.parse::<IpAddr>().ok().map(|ip| SocketAddr::new(ip, CONTROL_PORT))
}

// ---------------------------------------------------------------------------- TV side

/// What the TV hears from its phones, each told apart by a number of its own.
#[derive(Debug, PartialEq)]
pub enum Event {
    Cmd(u64, Box<Cmd>),
    Left(u64),
}

/// The TV's end: answers phones looking for it and takes their commands.
pub struct Receiver {
    cmds: Inbox<Event>,
    clients: Arc<Mutex<Vec<TcpStream>>>,
    /// The last state told, as its line, for phones that connect later.
    last: Arc<Mutex<Vec<u8>>>,
    peers: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
}

impl Receiver {
    /// Listen for phones until dropped. Fails if the control port can't be had.
    pub fn start(name: String, wake: Wake) -> std::io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, CONTROL_PORT))?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let (tx, cmds) = unbounded();
        let me = Self {
            cmds,
            clients: Arc::default(),
            last: Arc::default(),
            peers: Arc::default(),
            stop: Arc::default(),
        };
        let stop = me.stop.clone();
        std::thread::Builder::new()
            .name("tv-discovery".into())
            .spawn(move || answer(name, port, &stop))?;
        let (stop, clients, last, peers) = (me.stop.clone(), me.clients.clone(), me.last.clone(), me.peers.clone());
        std::thread::Builder::new()
            .name("tv-control".into())
            .spawn(move || accept(listener, tx, wake, clients, last, peers, &stop))?;
        Ok(me)
    }

    pub fn drain(&self) -> Vec<Event> {
        self.cmds.try_iter().collect()
    }

    /// How many phones are connected.
    #[cfg(test)]
    pub fn peers(&self) -> usize {
        self.peers.load(Ordering::Relaxed)
    }

    /// Tell every phone `state`, if it changed.
    pub fn publish(&self, state: &State) {
        let out = line(state);
        {
            let mut last = self.last.lock().unwrap();
            if *last == out {
                return;
            }
            last.clone_from(&out);
        }
        self.clients.lock().unwrap().retain_mut(|c| c.write_all(&out).is_ok());
    }
}

impl Drop for Receiver {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        for c in self.clients.lock().unwrap().drain(..) {
            let _ = c.shutdown(std::net::Shutdown::Both);
        }
    }
}

/// Answer phones looking for TVs, until `stop`.
fn answer(name: String, port: u16, stop: &AtomicBool) {
    let mut logged = false;
    while !stop.load(Ordering::Relaxed) {
        let socket = match UdpSocket::bind((Ipv4Addr::UNSPECIFIED, DISCOVERY_PORT)) {
            Ok(s) => s,
            Err(e) => {
                if !logged {
                    log::warn!("tv discovery on port {DISCOVERY_PORT}: {e}");
                    logged = true;
                }
                std::thread::sleep(Duration::from_secs(1));
                continue;
            }
        };
        let _ = socket.set_read_timeout(Some(Duration::from_millis(500)));
        let hello = serde_json::to_vec(&Hello { app: APP.into(), version: VERSION, name: name.clone(), port }).unwrap_or_default();
        let mut buf = [0u8; 64];
        while !stop.load(Ordering::Relaxed) {
            match socket.recv_from(&mut buf) {
                Ok((n, from)) if &buf[..n] == ASK => {
                    let _ = socket.send_to(&hello, from);
                }
                Ok(_) => {}
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted) => {}
                Err(e) => {
                    log::warn!("tv discovery: {e}");
                    break;
                }
            }
        }
    }
}

fn accept(
    listener: TcpListener,
    cmds: Sender<Event>,
    wake: Wake,
    clients: Arc<Mutex<Vec<TcpStream>>>,
    last: Arc<Mutex<Vec<u8>>>,
    peers: Arc<AtomicUsize>,
    stop: &Arc<AtomicBool>,
) {
    let mut next = 0u64;
    while !stop.load(Ordering::Relaxed) {
        let (stream, from) = match listener.accept() {
            Ok(s) => s,
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(150));
                continue;
            }
            Err(e) => {
                log::warn!("tv control: {e}");
                std::thread::sleep(Duration::from_millis(500));
                continue;
            }
        };
        log::info!("tv: phone connected from {from}");
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_nodelay(true);
        // A phone that stops reading mustn't hold up the TV's frames.
        let _ = stream.set_write_timeout(Some(Duration::from_millis(300)));
        let Ok(mut writer) = stream.try_clone() else { continue };
        let told = last.lock().unwrap().clone();
        if !told.is_empty() && writer.write_all(&told).is_err() {
            continue;
        }
        clients.lock().unwrap().push(writer);
        peers.fetch_add(1, Ordering::Relaxed);
        wake();
        next += 1;
        let peer = next;
        let (cmds, wake, left, stop) = (cmds.clone(), wake.clone(), peers.clone(), stop.clone());
        let spawned = std::thread::Builder::new().name("tv-phone".into()).spawn(move || {
            read_lines(stream, &stop, |text| match serde_json::from_str::<Cmd>(text) {
                Ok(cmd) => {
                    let _ = cmds.send(Event::Cmd(peer, Box::new(cmd)));
                    wake();
                }
                Err(e) => log::debug!("tv: a command not understood: {e}"),
            });
            left.fetch_sub(1, Ordering::Relaxed);
            let _ = cmds.send(Event::Left(peer));
            log::info!("tv: phone {from} left");
            wake();
        });
        if spawned.is_err() {
            peers.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

/// Each line `stream` sends, until it closes, fails or sends one too long.
fn read_lines(stream: TcpStream, stop: &AtomicBool, mut each: impl FnMut(&str)) {
    let mut reader = BufReader::new(stream);
    let mut buf = Vec::new();
    while !stop.load(Ordering::Relaxed) {
        buf.clear();
        match (&mut reader).take(MAX_LINE as u64).read_until(b'\n', &mut buf) {
            Ok(0) => return,
            Ok(_) if buf.last() != Some(&b'\n') => return,
            Ok(_) => {
                if let Ok(text) = std::str::from_utf8(&buf) {
                    each(text.trim_end());
                }
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return,
        }
    }
}


// ---------------------------------------------------------------------------- phone side

/// Looking for TVs, for a few seconds.
pub struct Scan {
    found: Arc<Mutex<Vec<Found>>>,
    done: Arc<AtomicBool>,
}

impl Scan {
    pub fn start(wake: Wake) -> Self {
        let me = Self { found: Arc::default(), done: Arc::default() };
        let (found, done) = (me.found.clone(), me.done.clone());
        let spawned = std::thread::Builder::new().name("tv-scan".into()).spawn(move || {
            if let Err(e) = scan(&found, &wake) {
                log::warn!("tv scan: {e}");
            }
            done.store(true, Ordering::Relaxed);
            wake();
        });
        if spawned.is_err() {
            me.done.store(true, Ordering::Relaxed);
        }
        me
    }

    pub fn found(&self) -> Vec<Found> {
        self.found.lock().unwrap().clone()
    }

    pub fn done(&self) -> bool {
        self.done.load(Ordering::Relaxed)
    }
}

fn scan(found: &Mutex<Vec<Found>>, wake: &Wake) -> std::io::Result<()> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    socket.set_broadcast(true)?;
    socket.set_read_timeout(Some(Duration::from_millis(200)))?;
    let targets = broadcasts(local_ip());
    let started = Instant::now();
    let mut asked = None::<Instant>;
    let mut buf = [0u8; 1024];
    while started.elapsed() < SCAN {
        // Again every so often: a broadcast can be lost on Wi-Fi.
        if asked.is_none_or(|t| t.elapsed() >= Duration::from_millis(700)) {
            for ip in &targets {
                let _ = socket.send_to(ASK, (*ip, DISCOVERY_PORT));
            }
            asked = Some(Instant::now());
        }
        match socket.recv_from(&mut buf) {
            Ok((n, from)) => {
                let Ok(hello) = serde_json::from_slice::<Hello>(&buf[..n]) else { continue };
                if hello.app != APP {
                    continue;
                }
                let tv = Found { name: hello.name, addr: SocketAddr::new(from.ip(), hello.port) };
                let mut list = found.lock().unwrap();
                if !list.iter().any(|f| f.addr == tv.addr) {
                    list.push(tv);
                    drop(list);
                    wake();
                }
            }
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted) => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Connecting,
    Connected,
    /// Couldn't connect, or the TV went away: why.
    Closed(String),
}

/// The phone's end: a connection to one TV.
pub struct Link {
    pub name: String,
    addr: SocketAddr,
    writer: Arc<Mutex<Option<TcpStream>>>,
    /// Sent once connected, in order.
    pending: Arc<Mutex<Vec<Cmd>>>,
    status: Arc<Mutex<Status>>,
    state: Arc<Mutex<Option<(State, Instant)>>>,
    stop: Arc<AtomicBool>,
}

impl Link {
    /// Connect to the TV at `addr`, saying `hello` ([`Cmd::Hello`]) first.
    pub fn connect(name: String, addr: SocketAddr, hello: Cmd, wake: Wake) -> Self {
        let me = Self {
            name,
            addr,
            writer: Arc::default(),
            pending: Arc::new(Mutex::new(vec![hello])),
            status: Arc::new(Mutex::new(Status::Connecting)),
            state: Arc::default(),
            stop: Arc::default(),
        };
        let (writer, pending, status, state, stop) = (me.writer.clone(), me.pending.clone(), me.status.clone(), me.state.clone(), me.stop.clone());
        let spawned = std::thread::Builder::new().name("tv-link".into()).spawn(move || {
            let why = match TcpStream::connect_timeout(&addr, Duration::from_secs(4)) {
                Ok(stream) => {
                    let _ = stream.set_nodelay(true);
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
                    match stream.try_clone() {
                        Ok(mut w) => {
                            let queued = std::mem::take(&mut *pending.lock().unwrap());
                            let sent = queued.iter().all(|c| w.write_all(&line(c)).is_ok());
                            *writer.lock().unwrap() = Some(w);
                            *status.lock().unwrap() = Status::Connected;
                            wake();
                            if sent {
                                read_lines(stream, &stop, |text| {
                                    if let Ok(s) = serde_json::from_str::<State>(text) {
                                        *state.lock().unwrap() = Some((s, Instant::now()));
                                        wake();
                                    }
                                });
                            }
                            "closed".to_owned()
                        }
                        Err(e) => e.to_string(),
                    }
                }
                Err(e) => e.to_string(),
            };
            writer.lock().unwrap().take();
            *status.lock().unwrap() = Status::Closed(why);
            wake();
        });
        if let Err(e) = spawned {
            *me.status.lock().unwrap() = Status::Closed(e.to_string());
        }
        me
    }

    pub fn status(&self) -> Status {
        self.status.lock().unwrap().clone()
    }

    /// The TV's address.
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn open(&self) -> bool {
        !matches!(self.status(), Status::Closed(_))
    }

    /// The TV's last state, and how long ago it was told.
    pub fn state(&self) -> Option<(State, Duration)> {
        self.state.lock().unwrap().as_ref().map(|(s, at)| (s.clone(), at.elapsed()))
    }

    /// Send `cmd`, or keep it until connected. A TV gone takes it with it.
    pub fn send(&self, cmd: Cmd) {
        let mut writer = self.writer.lock().unwrap();
        match writer.as_mut() {
            Some(w) => {
                if w.write_all(&line(&cmd)).is_err() {
                    let _ = w.shutdown(std::net::Shutdown::Both);
                    writer.take();
                }
            }
            None if self.status() == Status::Connecting => self.pending.lock().unwrap().push(cmd),
            None => {}
        }
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(w) = self.writer.lock().unwrap().take() {
            let _ = w.shutdown(std::net::Shutdown::Both);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_read_back_as_sent() {
        let cmds = [
            Cmd::Play { tracks: vec![Track { id: "a".into(), title: "A".into(), ..Default::default() }], index: 0, at: 12.5 },
            Cmd::Toggle,
            Cmd::Seek { at: 3.0 },
            Cmd::Volume { volume: 0.5 },
            Cmd::Collection { target: Target::Album("MPRE".into()), shuffle: true },
            Cmd::Press { key: RemoteKey::Ok },
            Cmd::Type { text: "abba".into(), go: true },
        ];
        for c in cmds {
            let text = line(&c);
            assert_eq!(text.last(), Some(&b'\n'));
            let back: Cmd = serde_json::from_slice(&text).unwrap();
            assert_eq!(back, c);
        }
        let toggle: Cmd = serde_json::from_str(r#"{"cmd":"toggle"}"#).unwrap();
        assert_eq!(toggle, Cmd::Toggle);
        let up: Cmd = serde_json::from_str(r#"{"cmd":"press","key":"up"}"#).unwrap();
        assert_eq!(up, Cmd::Press { key: RemoteKey::Up });
    }

    #[test]
    fn a_typed_address_gets_the_control_port() {
        assert_eq!(parse_addr(" 192.168.0.20 "), Some(SocketAddr::from(([192, 168, 0, 20], CONTROL_PORT))));
        assert_eq!(parse_addr("10.0.0.2:4000"), Some(SocketAddr::from(([10, 0, 0, 2], 4000))));
        assert_eq!(parse_addr("tv"), None);
    }

    #[test]
    fn the_network_broadcast_is_its_dot_255() {
        assert_eq!(broadcasts(Some(Ipv4Addr::new(192, 168, 1, 37))), vec![Ipv4Addr::BROADCAST, Ipv4Addr::new(192, 168, 1, 255)]);
        assert_eq!(broadcasts(None), vec![Ipv4Addr::BROADCAST]);
    }

    #[test]
    fn the_position_moves_on_only_while_playing() {
        let mut s = State { position: 10.0, duration: 11.0, playing: true, ..Default::default() };
        assert_eq!(s.position_after(Duration::from_millis(500)), 10.5);
        assert_eq!(s.position_after(Duration::from_secs(5)), 11.0);
        s.playing = false;
        assert_eq!(s.position_after(Duration::from_secs(5)), 10.0);
    }

    /// A phone connects to a TV over loopback, says who it is, sends a command, hears the
    /// state, and leaves.
    #[test]
    fn a_phone_drives_a_tv() {
        let tv = Receiver::start("Test TV".into(), Arc::new(|| {})).expect("control port free");
        tv.publish(&State { name: "Test TV".into(), title: "Song".into(), ..Default::default() });
        let hello = Cmd::Hello { name: "Phone".into(), id: "p1".into() };
        let phone = Link::connect("Test TV".into(), SocketAddr::from(([127, 0, 0, 1], CONTROL_PORT)), hello.clone(), Arc::new(|| {}));
        phone.send(Cmd::Toggle);
        let wait = Instant::now();
        let mut got = Vec::new();
        while got.len() < 2 && wait.elapsed() < Duration::from_secs(5) {
            got.extend(tv.drain());
            std::thread::sleep(Duration::from_millis(20));
        }
        let Some(Event::Cmd(peer, _)) = got.first() else { panic!("nothing heard: {got:?}") };
        let peer = *peer;
        assert_eq!(got, vec![Event::Cmd(peer, Box::new(hello)), Event::Cmd(peer, Box::new(Cmd::Toggle))]);
        while phone.state().is_none() && wait.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(phone.state().map(|(s, _)| s.title), Some("Song".into()));
        assert_eq!(tv.peers(), 1);
        drop(phone);
        let mut left = Vec::new();
        while left.is_empty() && wait.elapsed() < Duration::from_secs(5) {
            left = tv.drain();
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(left, vec![Event::Left(peer)]);
    }

    #[test]
    fn an_older_state_without_an_account_still_reads() {
        let s: State = serde_json::from_str(r#"{"name":"TV","title":"","artist":"","cover":null,"playing":false,"buffering":false,"position":0,"duration":0,"volume":1,"queue":[],"index":null}"#).unwrap();
        assert_eq!(s.account, None);
    }
}
