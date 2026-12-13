# Implementation Plan: Moments, and reactions at a moment in a song

**Branch**: `005-moments-marks` | **Date**: 2026-12-13 | **Spec**: [spec.md](./spec.md)

## Summary

`accounts` gets `moment` and `moment_at`; `posts` gets `moment`. `social_moment_of(a)`
gives the moment if it was set in the last six hours, and `social_card` carries it, so
every picture can show it. `social_post` tags posts with it. `social_moment_mix` gives a
moment's songs and who's in it now. `song_marks` keeps reactions at a second of a song;
`social_marks`, `social_mark` and `social_mark_delete` read, add and remove them.

On the app, `src/ui/moments.rs` draws the moments card and mix in the feed, the badge on
pictures, the dots on seek bars (through `ab_loop::paint_loop`, which every seek bar
calls, plus the phone's and the TV's own), the bubble, and the sheet.

## Technical Context

**Language/Version**: Rust (edition 2024), egui 0.37; SQL (Postgres 17)
**Primary Dependencies**: none new
**Storage**: `song_marks`; new columns on `accounts` and `posts` (Supabase)
**Testing**: SQL scenario with two test profiles; the app driven by script on the test profile, desktop and TV
**Target Platform**: Android phone and TV, Windows, macOS, Linux

## Constitution Check

- Text through `tr!`, in en-US, pt-BR and pt-PT.
- No table reachable directly: only `social_*` functions with the device's secret.
- One change: moments and marks, with the toast moved clear of the TV's taller bar so the
  reaction's confirmation isn't drawn over it.

## Design

- Marks for the playing song are asked for once per song (`Social::marks_for`), and again
  after a refresh or a reaction of mine.
- The bubble needs no state: it shows while the position is within four seconds after a
  mark, so seeking back shows it again.
- The sheet sits at the bottom on a phone and in the middle on a wide screen, as other sheets.
