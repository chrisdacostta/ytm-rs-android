-- Listening stats on the server, so the ranking is the same on every device (spec 003).
--
-- Each device sends its own day-by-day totals per song; a resend overwrites them, so a
-- retry never counts twice. The profile's numbers are the sum over its devices. Friends
-- see each other's totals only when "Show what I play" is on.

create table public.listens (
  device text not null,
  account uuid not null references public.accounts(id) on delete cascade,
  day int not null check (day between 0 and 100000),
  song text not null check (char_length(song) <= 80),
  secs real not null check (secs >= 0 and secs <= 86400),
  plays int not null check (plays between 0 and 10000),
  primary key (device, day, song)
);
create index listens_account_day on public.listens(account, day);

-- What each song is, shared by everyone (public facts about the song).
create table public.songs (
  id text primary key check (char_length(id) <= 80),
  title text not null check (char_length(title) <= 200),
  artist text not null default '' check (char_length(artist) <= 200),
  artist_id text check (artist_id is null or char_length(artist_id) <= 80),
  thumb text check (thumb is null or char_length(thumb) <= 500)
);

alter table public.listens enable row level security;
alter table public.songs enable row level security;
revoke all on public.listens, public.songs from anon, authenticated;

-- A device's totals: [{day, song, secs, plays, title, artist, artist_id, thumb}], at most 500.
create or replace function public.social_listens_put(p_secret text, p_rows jsonb) returns int
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret); h text := social_hash(p_secret);
begin
  if me is null then raise exception 'no account'; end if;
  if jsonb_typeof(p_rows) <> 'array' or jsonb_array_length(p_rows) > 500 then raise exception 'too many'; end if;
  insert into songs(id, title, artist, artist_id, thumb)
  select distinct on (r->>'song') left(r->>'song', 80), left(coalesce(r->>'title', ''), 200), left(coalesce(r->>'artist', ''), 200),
         left(r->>'artist_id', 80), left(r->>'thumb', 500)
  from jsonb_array_elements(p_rows) r where coalesce(r->>'song', '') <> '' and coalesce(r->>'title', '') <> ''
  on conflict (id) do update set title = excluded.title, artist = excluded.artist,
    artist_id = coalesce(excluded.artist_id, songs.artist_id), thumb = coalesce(excluded.thumb, songs.thumb);
  insert into listens(device, account, day, song, secs, plays)
  select h, me, (r->>'day')::int, left(r->>'song', 80),
         least(greatest((r->>'secs')::real, 0), 86400), least(greatest((r->>'plays')::int, 0), 10000)
  from jsonb_array_elements(p_rows) r where coalesce(r->>'song', '') <> ''
  on conflict (device, day, song) do update set account = excluded.account, secs = excluded.secs, plays = excluded.plays;
  return jsonb_array_length(p_rows);
end $$;

create or replace function public.social_today() returns int
language sql stable as $$ select (extract(epoch from now()) / 86400)::int $$;

-- One profile's numbers over the last `p_days` days (0: all), as the Stats page shows them.
create or replace function public.social_summary(p_account uuid, p_days int) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  with span as (select social_today() as today,
                       case when p_days > 0 then social_today() - p_days + 1 else 0 end as since),
  l as (select l.* from listens l, span where l.account = p_account and l.day >= span.since),
  per_song as (select song, sum(secs) secs, sum(plays) plays from l group by song having sum(secs) >= 1),
  per_artist as (select s.artist name, sum(p.secs) secs, sum(p.plays) plays, min(s.thumb) thumb
                 from per_song p join songs s on s.id = p.song where s.artist <> '' group by s.artist)
  select jsonb_build_object(
    'secs', coalesce((select sum(secs) from l), 0),
    'plays', coalesce((select sum(plays) from l), 0),
    'songs', (select count(*) from per_song),
    'artists', (select count(*) from per_artist),
    'days_listened', (select count(*) from (select day from l group by day having sum(secs) >= 1) d),
    'daily', (select jsonb_agg(coalesce((select sum(secs) from l where l.day = d), 0) order by d)
              from span, generate_series(span.today - (case when p_days > 0 then p_days else 30 end) + 1, span.today) d),
    'top_songs', coalesce((select jsonb_agg(jsonb_build_object('id', p.song, 'title', s.title, 'artist', s.artist,
                     'artist_id', s.artist_id, 'thumb', s.thumb, 'secs', p.secs, 'plays', p.plays) order by p.plays desc, p.secs desc)
                   from (select * from per_song order by plays desc, secs desc limit 10) p join songs s on s.id = p.song), '[]'),
    'top_artists', coalesce((select jsonb_agg(jsonb_build_object('name', name, 'secs', secs, 'plays', plays, 'thumb', thumb) order by secs desc)
                     from (select * from per_artist order by secs desc limit 5) a), '[]'))
$$;

-- My numbers, from all my devices.
create or replace function public.social_stats(p_secret text, p_days int) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  select social_summary(social_account(p_secret), p_days) where social_account(p_secret) is not null
$$;

-- Me and the people I follow who show what they play, by time listened.
create or replace function public.social_leaderboard(p_secret text, p_days int) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  with me as (select social_account(p_secret) as id),
  since as (select case when p_days > 0 then social_today() - p_days + 1 else 0 end as day),
  people as (select me.id from me where me.id is not null
             union select f.followee from follows f join accounts a on a.id = f.followee, me
             where f.follower = me.id and a.show_listening),
  totals as (select p.id, coalesce(sum(l.secs), 0) secs, coalesce(sum(l.plays), 0) plays
             from people p left join listens l on l.account = p.id and l.day >= (select day from since)
             group by p.id)
  select coalesce(jsonb_agg(social_card(a) || jsonb_build_object('secs', t.secs, 'plays', t.plays,
      'me', a.id = (select id from me),
      'top', (select s.title from listens l join songs s on s.id = l.song
              where l.account = a.id and l.day >= (select day from since)
              group by s.title order by sum(l.plays) desc, sum(l.secs) desc limit 1))
    order by t.secs desc), '[]')
  from (select * from totals order by secs desc limit 50) t join accounts a on a.id = t.id
$$;

-- Someone's profile page: who they are, counts, whether you follow each other, and,
-- if they show what they play, their week's top songs and latest posts.
create or replace function public.social_profile(p_secret text, p_account uuid) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  with me as (select social_account(p_secret) as id)
  select social_card(a) || jsonb_build_object(
    'followers', (select count(*) from follows where followee = a.id),
    'following_count', (select count(*) from follows where follower = a.id),
    'following', exists(select 1 from follows f, me where f.follower = me.id and f.followee = a.id),
    'follows_you', exists(select 1 from follows f, me where f.follower = a.id and f.followee = me.id),
    'shows', a.show_listening,
    'week', case when a.show_listening or a.id = (select id from me) then social_summary(a.id, 7) end,
    'posts', case when a.show_listening or a.id = (select id from me) then coalesce((
        select jsonb_agg(jsonb_build_object('id', p.id, 'kind', p.kind, 'target_kind', p.target_kind,
          'target_id', p.target_id, 'title', p.title, 'subtitle', p.subtitle, 'thumb', p.thumb, 'note', p.note,
          'at', extract(epoch from p.created_at)::bigint) order by p.id desc)
        from (select * from posts where account = a.id order by id desc limit 10) p), '[]') end)
  from accounts a, me where a.id = p_account and me.id is not null
$$;

-- The people who follow me, with whether I follow them back.
create or replace function public.social_followers(p_secret text) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  with me as (select social_account(p_secret) as id)
  select coalesce(jsonb_agg(social_card(a) || jsonb_build_object('following',
      exists(select 1 from follows g where g.follower = me.id and g.followee = a.id)) order by f.created_at desc), '[]')
  from follows f join accounts a on a.id = f.follower, me where f.followee = me.id
$$;

-- People to follow: followed by the people I follow, most shared first.
create or replace function public.social_suggestions(p_secret text) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  with me as (select social_account(p_secret) as id),
  picks as (select f2.followee id, count(*) n from follows f1 join follows f2 on f2.follower = f1.followee, me
            where f1.follower = me.id and f2.followee <> me.id
              and not exists(select 1 from follows x where x.follower = me.id and x.followee = f2.followee)
            group by f2.followee order by n desc limit 10)
  select coalesce(jsonb_agg(social_card(a) || jsonb_build_object('following', false, 'mutual', p.n) order by p.n desc), '[]')
  from picks p join accounts a on a.id = p.id where a.searchable
$$;

-- A device that joins another profile brings its listening along.
create or replace function public.social_join(p_hash text, p_account uuid, p_name text, p_platform text) returns void
language plpgsql security definer set search_path = public, extensions as $$
declare old uuid;
begin
  select account into old from devices where secret_hash = p_hash;
  if old = p_account then return; end if;
  insert into devices(secret_hash, account, name, platform)
  values (p_hash, p_account, left(coalesce(p_name, ''), 60),
          case when p_platform in ('phone', 'tv', 'computer') then p_platform else '' end)
  on conflict (secret_hash) do update set account = excluded.account, last_seen = now(),
    name = case when excluded.name <> '' then excluded.name else devices.name end,
    platform = case when excluded.platform <> '' then excluded.platform else devices.platform end;
  update listens set account = p_account where device = p_hash;
  if old is not null and not exists(select 1 from devices where account = old) then
    update posts set account = p_account where account = old;
    update listens set account = p_account where account = old;
    insert into follows(follower, followee) select p_account, followee from follows
      where follower = old and followee <> p_account on conflict do nothing;
    insert into follows(follower, followee) select follower, p_account from follows
      where followee = old and follower <> p_account on conflict do nothing;
    insert into hearts(post, account) select post, p_account from hearts where account = old on conflict do nothing;
    update messages set sender = p_account where sender = old;
    update messages set recipient = p_account where recipient = old;
    delete from accounts where id = old;
  end if;
end $$;

revoke all on function public.social_join(text, uuid, text, text), public.social_summary(uuid, int),
  public.social_today() from public, anon, authenticated;
grant execute on function
  public.social_listens_put(text, jsonb), public.social_stats(text, int), public.social_leaderboard(text, int),
  public.social_profile(text, uuid), public.social_followers(text), public.social_suggestions(text)
to anon;
