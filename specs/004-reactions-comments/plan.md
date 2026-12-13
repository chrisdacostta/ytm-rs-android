# Implementation Plan: Reactions, comments, blocking and reporting

**Branch**: `004-reactions-comments` | **Date**: 2026-12-13 | **Spec**: [spec.md](./spec.md)

## Summary

`reactions` replaces `hearts` (copied over as kind `heart`, and `social_heart` keeps
working on it). `comments` holds comments and one level of replies, with a `hidden` flag
the post's author sets. `blocks` and `reports` are new. `social_apart(a, b)` says whether
either blocked the other, and the feed, profile, search, suggestions, follow, send and
inbox functions now check it. On the app, `social_talk.rs` draws the reaction bar and
picker, the comments page, the Block/Report row and the reasons box.

## Technical Context

**Language/Version**: Rust (edition 2024), egui 0.37; SQL (Postgres 17)
**Primary Dependencies**: none new
**Storage**: `reactions`, `comments`, `blocks`, `reports` (Supabase)
**Testing**: SQL scenario with two test profiles; the app driven by script on the test profile
**Target Platform**: Android phone and TV, Windows, macOS, Linux
**Project Type**: native app + Supabase functions

## Constitution Check

- Text through `tr!`, in en-US, pt-BR and pt-PT.
- Tables closed to direct access; functions check the device's secret.
- Works with a remote: the picker opens in place, Block asks for a second press instead of a dialog.

## Structure

- `supabase/migrations/20261213060000_reactions_comments.sql`
- `src/social.rs`: `Reacts`, `Comment`, `Thread`; `react`, `open_thread`, `comment`, `delete_comment`, `hide_comment`, `block`, `load_blocked`, `report`
- `src/ui/social_talk.rs`: `bar`, `picker`, `thread`, `guard`, `report_box`
- `src/ui/social.rs`: the feed and profile posts use `bar`; the person page `guard`; my profile lists who I blocked
