### The phone's own screens: the bottom bar, the listening stats (beta) and the community.

nav-home = Home
nav-together = Together
nav-settings = Settings
mobile-search-music = Search music
mobile-new-releases = New releases
mobile-export-note = To save a copy outside the app, open a downloaded song's menu and tap Export to Files.
mobile-export-to-files = Export to Files

stats-title = My Ranking
stats-beta = Beta
stats-beta-note = In testing: kept on this device and in your Google account's backup, and the numbers may change.
stats-period-week = 7 days
stats-period-month = 30 days
stats-period-all = All time
stats-time = Time listened
stats-days-count = { $count ->
    [one] Listened on { $count } day
   *[other] Listened on { $count } days
}
stats-plays = Plays
stats-songs = Songs
stats-artists = Artists
stats-daily = Day by day
stats-top-artists = Top artists
stats-top-songs = Top songs
stats-plays-count = { $count ->
    [one] { $count } play
   *[other] { $count } plays
}
stats-empty = Nothing yet. Play some music and your ranking shows up here.
stats-share = Share
stats-clear = Clear ranking
stats-cleared = Ranking cleared
stats-copied = Ranking copied
stats-share-heading = My music ranking · { $period }
stats-share-time = Time listened: { $time }
stats-share-top-artist = Top artist: { $name }
stats-share-top-song = Top song: { $title } — { $artist }

community-telegram = Telegram community
community-telegram-desc = News and updates first. The channel opens soon.
community-soon = Soon
community-soon-toast = The Telegram channel opens soon.

## Sound settings per headphone (Settings › Equalizer).
output-title = Headphones and speakers
output-playing-on = Playing on
output-unknown = Checking…
output-speaker = Phone speaker
output-wired = Wired headphones
output-usb = USB headphones
output-bluetooth = Bluetooth
output-profiles = Settings per headphone
output-profiles-desc = Remembers the equalizer, volume normalization and high-quality audio for each headphone, speaker or car, and brings them back when it connects.
output-profile-applied = { $name }: its sound settings are back
output-now = Playing on { $name }

## The phone's home panel.
home-hello = Hello!
home-hello-name = Hello, { $name }
home-pick-up = Continue listening
home-ranking-week = { $time } this week
home-ranking-start = Play some music to start your ranking

## A new version of the phone app.
update-available = New version available
update-tap = Tap to download and install · { $version }
update-later = Later
update-downloading-pct = Downloading update… { $percent }%
update-keep-open = Keep the app open until it finishes
update-ready = Ready to install
update-install-tap = Confirm on the screen Android shows, or tap here again
update-failed = The update didn't download
update-retry = Tap to try again
update-now = Update now
update-version-size = Version { $version } · { $size } MB
update-sheet-note = It downloads here and installs over this one. Nothing is lost.
update-progress-mb = { $done } of { $total } MB
update-hide = Hide
update-install = Install
update-install-note = Confirm on the screen Android shows to finish.
update-failed-note = Check your connection and try again.
update-retry-short = Try again

## The phone's first start, and what's new after an update.
welcome-title = Welcome
welcome-sub = Your music, your way: listen, download and see your ranking.
welcome-google = Sign in with Google
welcome-guest = Continue without an account
welcome-note = You can sign in later in Settings › Account.
whatsnew-title = What's new
whatsnew-update = Updates download inside the app, with their progress, and install over it: nothing is lost.
whatsnew-home = A new Home: continue listening, your week's ranking and shortcuts.
whatsnew-ranking = My Ranking (beta): your most played songs and artists.
whatsnew-sound = Sound settings per headphone, and Android Auto in the car.
whatsnew-downloads = Downloaded songs are marked in green again.
whatsnew-ok = Got it
whatsnew-friends = Friends (beta): a profile with your photo, follow people, see what they play and send them songs.

## Friends (beta): profile, feed and inbox
home-friends-sub = What your friends are playing
home-friends-start = Create your profile and follow friends
social-title = Friends
social-refresh = Refresh
social-loading = Loading…
social-tab-feed = Feed
social-tab-inbox = Messages
social-tab-profile = Profile
social-intro = Create a profile to follow friends, see what they play and send each other songs. No email or password: to have it on your other devices, connect them with a code or with Google.
social-handle = Username
social-name = Name
social-handle-rules = 3 to 24 characters: lowercase letters, numbers, dot or underscore.
social-create = Create profile
social-privacy-note = You choose in Profile whether friends see what you play.
social-feed-empty = Nothing here yet. Follow friends and what they play shows up here.
social-find-people = Find friends
social-shared-verb = shared
social-listened-verb = is playing
social-photo = Change photo
social-counts =
    { $followers ->
        [one] 1 follower
       *[other] { $followers } followers
    } · { $following } following
social-show-listening = Show what I play
social-show-listening-desc = Songs you play post to your followers' feed.
social-searchable = Others can find me
social-searchable-desc = Your username shows up in search.
social-search-hint = Search by username or name
social-following = Following
social-delete = Delete profile
social-following-button = Following
social-follow = Follow
social-kind-playlist = Playlist
social-kind-album = Album
social-kind-song = Song
social-ago-now = now
social-ago-min = { $count } min
social-ago-hours = { $count } h
social-ago-days = { $count } d
social-send-title = Send to friends
social-need-profile = Create your profile in Friends first.
social-note-hint = Add a message (optional)
social-share-feed = Post to my feed
social-follow-first = Follow friends to send them music.
social-send-menu = Send to friends
social-photo-failed = Couldn't use that photo.
social-shared = Posted to your feed
social-sent = Sent to { $name }
social-handle-taken = That username is taken.
social-too-many = Too many at once. Try again in a while.
social-offline = Couldn't reach the server. Check your connection.
settings-welcome-again = Welcome screen
settings-welcome-again-desc = The screen shown on the first start, with sign-in.
settings-welcome-show = Show
tv-play-on-tv = Play on TV
tv-help = Open flowplay on your Fire TV Stick or Android TV. The TV and this phone need to be on the same Wi-Fi.
tv-looking = Looking for TVs on your Wi-Fi…
tv-none-found = No TV found
tv-search-again = Search again
tv-type-ip = Or type the TV's IP address (in the TV's network settings)
tv-connect = Connect
tv-bad-ip = That isn't an IP address, like 192.168.0.10
tv-connecting = Connecting to { $name }…
tv-playing-on = Playing on { $name }
tv-nothing = Nothing playing on the TV
tv-disconnect = Disconnect
tv-connected-to = Connected to { $name }
tv-connected-desc = Browse and play here; it plays on the TV.
tv-connected-button = Connected to a TV
tv-remote = Remote
tv-type-hint = Type to search on the TV
tv-key-up = Up
tv-key-down = Down
tv-key-left = Left
tv-key-right = Right
tv-key-back = Back
tv-key-home = Home
tv-disconnected = Disconnected from { $name }
tv-failed = Couldn't connect to { $name }
tv-queue = Up next on the TV
tv-be-a-tv = Use this device as a TV
tv-be-a-tv-desc = Phones on the same Wi-Fi can find it and play on it.
tv-phones = { $count ->
    [one] 1 phone connected
   *[other] { $count } phones connected
}
tv-exit = Exit TV mode
tv-tagline = Play fluido
tv-profiles-phone = To play from a phone: open flowplay, tap the TV button on Home and pick { $name }.
tv-busy = Couldn't start the TV receiver: { $error }
tv-update-available = Update ready · press ▲ to install
tv-update-downloading = Downloading the update: { $percent }%
tv-update-installing = Confirm the install on screen · ▲ asks again
tv-update-failed = The update didn't go through · press ▲ to try again
tv-from-phone = Playing from { $name }
tv-phone-connected = { $name } connected
tv-using-account = Using { $name }'s account
tv-account-use = Use my account on the TV
tv-account-mine = The TV is using your account
tv-account-desc = Sign in to Google here and the TV plays from your library, playlists and likes. It's a sign-in for the TV alone; this phone stays as it is.
tv-account-sent = Signing the TV in…

## "Play X" from a voice assistant.
voice-playing = Playing { $name }
voice-nothing = Nothing found for “{ $query }”

## TV profiles: "Who's listening?"
tv-profiles-title = Who's listening?
tv-profiles-remove = Pick a profile to remove
tv-profiles-manage = Manage profiles
tv-profiles-done = Done
tv-profile-guest = Guest
tv-profile-add = Add profile
tv-profile-new = New profile
tv-profile-switch = Switch profile
tv-profile-removed = { $name } removed
tv-profile-signing-in = Signing in…
tv-profile-hint = Add profile shows a code: point your phone's camera at it, no typing.
tv-add-step-scan = Point your phone's camera at the code.
tv-add-step-open = Open the link in flowplay.
tv-add-step-sign-in = Sign in with Google on the phone. Your profile shows up here.
tv-add-no-app = No flowplay on the phone yet? The link gets it for you.
tv-add-no-network = Connect the TV to Wi-Fi
tv-add-phone = { $name } is connected: finish signing in on the phone.
tv-add-here = Sign in on the TV instead
tv-add-back = Back
social-have-profile = Already have a profile?
social-have-profile-desc = Bring the profile you made on another phone, TV or computer: same friends, same feed.
social-use-code = Use a code
social-google = Sign in with Google
social-cancel = Cancel
social-code-how = On a device that's already in, open Friends › Profile › Devices and type this code.
social-code-waiting = Waiting for the code… This page moves on by itself.
social-code-expired = This code expired.
social-code-new = New code
social-code-bad = That code didn't work. Check it on the new device, or make a new one.
social-code-hint = Code shown on the new device
social-code-connect = Connect device
social-devices = Devices
social-device-this = This device
social-device-seen = Used { $when } ago
social-device-unnamed = Unnamed device
social-device-remove = Remove { $name }
social-device-computer = Computer
social-device-added = Device connected
social-device-joined = Your profile is on this device now
social-add-device = To add a device, open Friends on it, tap “Use a code” and type here the code it shows.
social-google-waiting = Finish signing in with Google in the browser. This page moves on by itself.
social-google-new = No profile uses that Google account yet. Create yours here: it's tied to that Google account.
social-google-failed = Google sign-in didn't finish. Try again.
social-google-connect = Connect Google account
social-google-connect-desc = Then signing in with Google on any device brings this profile there.
social-google-on = Google account connected
social-google-on-desc = Sign in with Google on another device to bring this profile there.
social-google-off = Disconnect
social-google-added = Google account connected
stats-all-devices = From all your devices with your Friends profile.
stats-friends = Friends ranking
stats-friends-invite = Make a Friends profile to see how much your friends listen, and to have the same numbers on every device.
stats-friends-empty = Follow friends to see them here.
social-side-ranking = This week's ranking
social-see-ranking = See the full ranking
social-suggestions = People you may know
social-followers = Followers
social-you = you
social-no-plays = Nothing played yet
social-back = Back
social-follows-you = follows you
social-private = They keep what they play private.
social-their-week = Their week
social-week-line = { $time } · { $plays } plays
social-their-posts = Latest

## Friends: reactions, comments, blocking and reporting
social-react = React
social-react-heart = Love it
social-react-fire = On fire
social-react-repeat = On repeat
social-react-chills = Chills
social-react-dance = Makes me dance
social-comment = Comment
social-comments = Comments
social-comments-count = { $count ->
    [one] 1 comment
   *[other] { $count } comments
}
social-no-comments = No comments yet. Say what you think of it.
social-comment-hint = Write a comment…
social-send-comment = Send comment
social-comment-hidden = Hidden from others
social-reply = Reply
social-replying-to = Replying to { $name }
social-hide = Hide
social-unhide = Show
social-delete-comment = Delete
social-report = Report
social-report-person = Report { $name }
social-report-comment = Report { $name }'s comment
social-report-why = Why? It goes to the people who look after Friends. They won't know it was you.
social-report-spam = Spam
social-report-abuse = Harassment or bullying
social-report-hate = Hate
social-report-other = Something else
social-report-done = Thanks. The report was sent.
social-block = Block
social-block-sure = Press again to block
social-unblock = Unblock
social-blocked = Blocked
social-blocked-done = Blocked. You won't see each other in Friends.
social-unblocked-done = Unblocked
social-you-blocked = You blocked { $name }. Neither of you sees the other's posts, and neither can follow the other.

## Friends: moments, and reactions at a moment in a song
moment-title = Where are you listening?
moment-desc = Pick a moment for a mix of what your friends play there. It shows on your picture for a few hours.
moment-gym = Gym
moment-home = Home
moment-work = Work
moment-car = Car
moment-study = Study
moment-party = Party
moment-mix = Friends' mix · { $moment }
moment-mix-count = { $count ->
    [one] 1 song your friends played here
   *[other] { $count } songs your friends played here
}
moment-mix-empty = Nothing here yet. What you play now goes into this mix.
moment-play = Play the mix
moment-now-one = { $name } is here too
moment-now-more = { $count ->
    [one] { $name } and 1 more are here too
   *[other] { $name } and { $count } more are here too
}
mark-react-here = React here
mark-title = React at { $time }
mark-desc = People who follow you see it when the song gets here.
mark-note-hint = Say something about this part (optional)
mark-post = Post reaction
mark-posted = Reaction added at { $time }
mark-mine = Your reactions on this song
mark-remove = Remove reaction

## Friends: chat
chat-start = Start a chat
chat-conversations = Conversations
chat-empty = No conversations yet. Talk to someone you follow, or who follows you, from their profile.
chat-you = You: { $text }
chat-say-hi = Say hi to { $name }, or send them a song.
chat-seen = Seen
chat-unsend = Delete for everyone
chat-hint = Message
chat-send = Send
chat-send-playing = Send what's playing: { $title }
chat-message = Message
chat-cannot-talk = You can talk with people who follow you or whom you follow.

## Searching on a TV: the keyboard on screen.
tv-search-hint = Search songs, artists and albums
tv-search-space = Space
tv-search-erase = Erase
tv-search-clear = Clear
tv-search-go = Search
tv-search-suggestions = Suggestions
tv-search-start = Type with the arrows and OK.
tv-search-enter = Press Search to see the results.
