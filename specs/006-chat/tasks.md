# Tasks: Chat

**Input**: Design documents from `/specs/006-chat/`

## Phase 2: Foundational

- [x] T001 `messages.body`; song columns optional; `messages_pair` index
- [x] T002 `social_can_talk`, `social_message` (internal)

## Phase 3: User Story 1 - Talk to a friend (P1) 🎯 MVP

- [x] T003 [US1] `social_chats`, `social_chat`, `social_say`, `social_unsay`
- [x] T004 [US1] `Chat`, `ChatMessage`, `Conversation` and their methods in `src/social.rs`
- [x] T005 [US1] Messages tab, conversation page, composer with "send what's playing", Message button

## Phase 4: User Story 2 - Seen and unread (P1)

- [x] T006 [US2] "Seen" under my last message; unread from the conversations

## Phase 5: User Story 3 - Messages arrive (P1)

- [x] T007 [US3] `chat::keep` polls; toast for a new message outside its conversation

## Phase 6: Polish

- [x] T008 Locales en-US, pt-BR, pt-PT; the share sheet sends through `social_say`
