# Tasks: Moments, and reactions at a moment in a song

**Input**: Design documents from `/specs/005-moments-marks/`

## Phase 2: Foundational

- [x] T001 `moment`/`moment_at` on accounts, `moment` on posts, `song_marks`, closed to direct access
- [x] T002 `social_moment_of`; `social_card` carries the moment; `social_join` moves marks

## Phase 3: User Story 1 - Say where I'm listening (P1) 🎯 MVP

- [x] T003 [US1] `social_moment`; `social_post` tags posts
- [x] T004 [US1] Moments card with six chips in `src/ui/moments.rs`; badge on `avatar()`

## Phase 4: User Story 2 - The friends' mix (P1)

- [x] T005 [US2] `social_moment_mix`
- [x] T006 [US2] Who's here now, and the mix card that plays it

## Phase 5: User Story 3 - React at a second (P1)

- [x] T007 [US3] `social_mark` (rate limit, 10 per song), `social_mark_delete`
- [x] T008 [US3] Sheet; opened from the seek bar menu, the phone pill and the TV bar button

## Phase 6: User Story 4 - See friends' reactions (P1)

- [x] T009 [US4] `social_marks`
- [x] T010 [US4] Dots on every seek bar; the bubble over the player bar

## Phase 7: Polish

- [x] T011 Locales en-US, pt-BR, pt-PT
- [x] T012 Toast clear of the TV bar
