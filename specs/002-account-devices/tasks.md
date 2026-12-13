# Tasks: One profile on every device

**Input**: Design documents from `/specs/002-account-devices/`
**Prerequisites**: plan.md, spec.md

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [x] T001 Keep the first server schema in `supabase/migrations/20261210051952_social_schema.sql`

## Phase 2: Foundational

- [x] T002 `devices` table, existing secrets moved into it, `social_account` reads it, in `supabase/migrations/20261213020858_devices.sql`
- [x] T003 `social_join`: move a device, fold an emptied profile into the new one
- [x] T004 `social_hello`, `social_devices`, `social_device_remove`; `social_me` adds `google`, `devices`
- [x] T005 [P] Device kind from the UI and device name in `src/social.rs`, `src/ui/tv.rs`

## Phase 3: User Story 1 - Code (Priority: P1) 🎯 MVP

- [x] T006 [US1] `social_link_request`, `social_link_check`, `social_link_approve` with 10 tries an hour
- [x] T007 [US1] Client: `join_with_code`, `approve`, polling in `src/social.rs`
- [x] T008 [US1] Sign-up "Already have a profile?" and the big code screen in `src/ui/social.rs`
- [x] T009 [US1] Run: show a code, approve from another profile, the app joins

## Phase 4: User Story 2 - Google (Priority: P2)

- [x] T010 [US2] `google_logins`, `social_google_begin/check/finish/forget`, `accounts.google_sub`
- [x] T011 [US2] Edge function `supabase/functions/google-login/index.ts` (verify_jwt off; its own state)
- [x] T012 [US2] Client: `google`, `forget_google`, browser opening from the page
- [x] T013 [US2] Profile: connect / disconnect Google

## Phase 5: User Story 3 - Devices (Priority: P2)

- [x] T014 [US3] Profile › Devices list with kind icon, "This device", remove

## Phase N: Polish

- [x] T015 [P] Strings in `locales/{en-US,pt-BR,pt-PT}/mobile.ftl`
- [x] T016 Security advisors: internal functions not callable from outside
- [ ] T017 Owner: Google Cloud OAuth client and the function's secrets (see the PR)
