# Tasks: The same ranking on every device, with friends

**Input**: Design documents from `/specs/003-synced-ranking/`

## Phase 2: Foundational

- [x] T001 `listens`, `songs`, `social_listens_put` (500 rows a call, overwrite) in `supabase/migrations/20261213040000_listening.sql`
- [x] T002 `social_summary`, `social_stats` returning what `Summary` holds
- [x] T003 `social_join` moves a device's listening with it
- [x] T004 [P] `Stats::unsent`, `Stats::sent`, `Ranked::id` in `src/stats.rs`

## Phase 3: User Story 1 - My numbers from every device (P1) 🎯 MVP

- [x] T005 [US1] `Social::send_listening` in chunks; `App::send_listening` every 5 min while playing, and on opening My Ranking
- [x] T006 [US1] My Ranking uses `Totals::summary` with a profile, local numbers without

## Phase 4: User Story 2 - Friends ranking (P1)

- [x] T007 [US2] `social_leaderboard` (me + followed who show what they play)
- [x] T008 [US2] Friends ranking on My Ranking; invitation without a profile
- [x] T009 [US2] Side column on Friends at 1040 points and wider

## Phase 5: User Story 3 - Profiles, followers, suggestions (P2)

- [x] T010 [US3] `social_profile`, `social_followers`, `social_suggestions`
- [x] T011 [US3] Profile page; people, authors and ranking rows open it
- [x] T012 [US3] Followers and suggestions on my profile

## Phase N: Polish

- [x] T013 Strings; follower count plural
- [x] T014 Centered column on wide screens for Friends and My Ranking
- [x] T015 Run on 1200 and 1700 wide windows and TV mode
