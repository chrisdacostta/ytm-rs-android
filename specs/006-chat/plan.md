# Implementation Plan: Chat

**Branch**: `006-chat` | **Date**: 2026-12-13 | **Spec**: [spec.md](./spec.md)

## Summary

`messages` already held songs sent to a friend. It gets `body` for words, and its song
columns may be empty. `social_can_talk` says whether two people can talk;
`social_message` shapes one for the app; `social_chats`, `social_chat`, `social_say` and
`social_unsay` list conversations, open one (marking theirs as seen), send and take back.
The share sheet now sends through `social_say` too.

On the app, `src/ui/chat.rs` draws the Messages tab, the conversation page and the
Message button on profiles, and asks the server for news every 6 s with a conversation
on screen and every 45 s otherwise.

## Technical Context

**Language/Version**: Rust (edition 2024), egui 0.37; SQL (Postgres 17)
**Primary Dependencies**: none new
**Storage**: `messages` (Supabase)
**Testing**: SQL scenario with two test profiles; the app driven by script while the other profile writes through SQL

## Constitution Check

- Text through `tr!`, in en-US, pt-BR and pt-PT.
- No table reachable directly: only `social_*` functions with the device's secret.

## Not in this step

- Notifications while the app is closed need a push service (Firebase on Android); polling
  only works while it's open.
