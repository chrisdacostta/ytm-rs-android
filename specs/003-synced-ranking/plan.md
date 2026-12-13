# Implementation Plan: The same ranking on every device, with friends

**Branch**: `003-synced-ranking` | **Date**: 2026-12-13 | **Spec**: [spec.md](./spec.md)

## Summary

`listens` keeps each device's daily totals per song (key: device, day, song), `songs` what
each song is. `social_summary` builds the same numbers the Stats page already draws, so the
page swaps its local `Summary` for the server's. Leaderboard, profile, followers and
suggestions are new `social_*` functions. Wide screens get a centered column, and Friends
a side column.

## Technical Context

**Language/Version**: Rust (edition 2024), egui 0.37; SQL (Postgres 17)
**Primary Dependencies**: none new
**Storage**: `listens`, `songs`; `listening-stats.json` gains `sent` (last day sent)
**Testing**: SQL scenario (resend overwrites, sums, ranking order, privacy), app runs on PC sizes and TV
**Target Platform**: Android phone and TV, Windows, macOS, Linux
**Project Type**: native app + Supabase functions
**Performance Goals**: one upload at most every 5 min while playing; rows only from the day before the last sent
**Constraints**: tables only through functions; friends see only what people chose to show
**Scale/Scope**: 7 server functions, 2 pages changed, 1 new page (profile)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- I. One app, every screen: column capped at 720 points; side column on wide screens; TV keeps its size. ✅
- II. Fast on small devices: incremental uploads; server sums. ✅
- III. People's data: listening shown to followers only with "Show what I play"; deleted with the profile. ✅
- IV. Text through translations. ✅
- V. Checked: SQL scenario, app on 1200 and 1700 wide, TV mode. ✅

## Project Structure

```text
supabase/migrations/20261213040000_listening.sql
src/stats.rs              # unsent rows, last day sent, song id in Ranked
src/social.rs             # send_listening, ranking, profile, followers, suggestions
src/ui/integrations.rs    # when to send
src/ui/stats.rs           # server numbers, friends ranking
src/ui/social.rs          # profile page, side column, centered column, lists
locales/{en-US,pt-BR,pt-PT}/mobile.ftl
```

## Complexity Tracking

None.
