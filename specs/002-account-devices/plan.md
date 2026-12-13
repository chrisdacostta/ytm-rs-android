# Implementation Plan: One profile on every device

**Branch**: `002-account-devices` | **Date**: 2026-12-13 | **Spec**: [spec.md](./spec.md)

## Summary

The server's `accounts.secret_hash` moves to a `devices` table, so several secrets reach one
profile. Two ways to add a device: a 6-digit code (`link_codes`), and Google sign-in through
an edge function that keeps only Google's `sub`. The app gets a Devices section in Profile
and a "Already have a profile?" choice on sign-up.

## Technical Context

**Language/Version**: Rust (edition 2024), egui 0.37; SQL (Postgres 17); TypeScript (Deno, edge function)
**Primary Dependencies**: reqwest, tokio (already used by `src/social.rs`)
**Storage**: Supabase tables `devices`, `link_codes`, `link_tries`, `google_logins`; `accounts.google_sub`
**Testing**: SQL run against the project (register, code, approve, merge, Google finish), app runs
**Target Platform**: Android phone and TV, Windows, macOS, Linux
**Project Type**: native app + Supabase functions
**Performance Goals**: one small request every 3 s only while waiting on a code or Google
**Constraints**: no secrets in the repository; tables only through `social_*` functions
**Scale/Scope**: 10 server functions, 1 edge function, 2 app screens

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- I. One app, every screen: big code readable on a TV; same screens on phone and PC. ✅
- II. Fast on small devices: polling only while waiting, every 3 s. ✅
- III. People's data: only Google's `sub` kept; tables closed; removing a device or the profile works. ✅
- IV. Text through translations: `social-*` strings in en-US, pt-BR, pt-PT. ✅
- V. Checked: SQL scenario run, then the app showing a code and joining when approved. ✅

## Project Structure

### Documentation (this feature)

```text
specs/002-account-devices/
├── spec.md
├── plan.md
└── tasks.md
```

### Source Code (repository root)

```text
supabase/migrations/20261210051952_social_schema.sql   # the first schema, as applied
supabase/migrations/20261213020858_devices.sql         # devices, codes, Google
supabase/migrations/20261213020959_device_join_names.sql
supabase/functions/google-login/index.ts              # Google sign-in
src/social.rs                                         # client: devices, codes, Google, polling
src/ui/social.rs                                      # sign-up choice, code screen, Devices
src/ui/tv.rs                                          # tells the client the device kind
locales/{en-US,pt-BR,pt-PT}/mobile.ftl
```

## Complexity Tracking

None.
