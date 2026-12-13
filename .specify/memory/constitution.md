# ytm-rs Android Constitution

Every feature is built spec first, following [spec-kit](https://github.com/github/spec-kit):
`specs/NNN-feature/spec.md` (what and why), then `plan.md` (how), then `tasks.md` (the work,
in order), then the code. This file holds the rules each plan is checked against.

## Core Principles

### I. One app, every screen
A feature works on the phone, the computer and the TV. On a TV it is driven with the
remote alone (arrows, OK, Back, Menu), stays inside the 5% overscan margin, and shows its
focus as the white frame. Layouts follow the space they have, not the device's name.

### II. Fast on small devices
The TV stick and older phones set the bar. Nothing redraws every frame unless it moves;
no work on the drawing thread that a worker can do; network calls never block the UI.
Effects that cost processor time have a light path for TVs.

### III. People's data is theirs (NON-NEGOTIABLE)
The social server's tables are reached only through its functions, which check who is
asking. Only what a feature needs leaves the device: a name, a photo, listening time,
and what people choose to post. Anyone can block or report anyone, and can delete
their account and everything in it. Secrets never go in the repository.

### IV. Text through translations
Text people see goes through `tr!`, with American English in `locales/en-US/` and
Portuguese in `locales/pt-BR/` and `locales/pt-PT/`.

### V. Checked before it ships
`cargo clippy --locked --all-targets -- -D warnings` (no new warnings) and
`cargo test --locked` pass, the Android library builds, and the change is tried in the
running app. A parser, calculation or server function gets a test.

## Delivery

- One pull request, one change, with the pull request template filled in.
- At most two open pull requests at a time.
- A feature's spec, plan and tasks go in the same pull request as its code.
- Changes to the social server (Supabase) go in as migrations in `supabase/migrations/`.

## Governance

This constitution sits under `AGENTS.md` and `CONTRIBUTING.md`; where they disagree,
they win. Amend it in its own pull request, and bump the version.

**Version**: 1.0.0 | **Ratified**: 2026-12-13 | **Last Amended**: 2026-12-13
