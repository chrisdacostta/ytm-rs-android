# Tasks: Reactions, comments, blocking and reporting

**Input**: Design documents from `/specs/004-reactions-comments/`

## Phase 2: Foundational

- [x] T001 `reactions` (hearts copied in), `comments`, `blocks`, `reports`, closed to direct access
- [x] T002 `social_apart`, `social_sees`, `social_reactions` (internal)
- [x] T003 Feed, profile, search, suggestions, follow, send, inbox respect blocks; `social_join` carries the new tables

## Phase 3: User Story 1 - React with a name (P1) 🎯 MVP

- [x] T004 [US1] `social_react`, `social_reacted`; `social_heart` on reactions
- [x] T005 [US1] `Reacts` in posts; `Social::react` updates the feed, the profile and the thread at once
- [x] T006 [US1] Reaction bar and picker in `src/ui/social_talk.rs`

## Phase 4: User Story 2 - Comments with replies (P1)

- [x] T007 [US2] `social_comments`, `social_comment` (one level), `social_comment_delete`
- [x] T008 [US2] Comments page with replies and the box at the bottom

## Phase 5: User Story 3 - Keep my posts clean (P1)

- [x] T009 [US3] `social_comment_hide`; Hide/Show on comments under my posts

## Phase 6: User Story 4 - Block and report (P1)

- [x] T010 [US4] `social_block`, `social_blocked`, `social_report`
- [x] T011 [US4] Block (twice) and Report on profiles and comments; reasons box; Blocked list with Unblock

## Phase 7: Polish

- [x] T012 Strings in en-US, pt-BR, pt-PT
- [x] T013 SQL scenario and app run on the test profile
