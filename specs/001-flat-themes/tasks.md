# Tasks: Pure black and white modes

**Input**: Design documents from `/specs/001-flat-themes/`
**Prerequisites**: plan.md, spec.md

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [x] T001 Add spec-kit constitution in `.specify/memory/constitution.md`

## Phase 2: Foundational

- [x] T002 Add `Black` and `White` to `Appearance` (keys, labels, `is_light`) in `src/theme.rs`
- [x] T003 Add `Appearance::colors()` returning each flat mode's `FileTheme` in `src/theme.rs`
- [x] T004 Use the mode's colors when no theme file is picked, in `src/ui/mod.rs` `file_theme()`

## Phase 3: User Story 1 - Pure black (Priority: P1) 🎯 MVP

- [x] T005 [P] [US1] Label `ui-mode-black` in `locales/*/window.ftl`
- [x] T006 [US1] Test: keys round-trip, black is #000000 and dark, in `src/theme.rs`

## Phase 4: User Story 2 - White (Priority: P1)

- [x] T007 [P] [US2] Label `ui-mode-white` in `locales/*/window.ftl`
- [x] T008 [US2] Test: white is #FFFFFF and light, in `src/theme.rs`

## Phase N: Polish

- [x] T009 Run the app in each mode and check pages, menus and now playing
