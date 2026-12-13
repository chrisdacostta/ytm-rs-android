# Feature Specification: Chat

**Feature Branch**: `006-chat`
**Created**: 2026-12-13
**Status**: Implemented
**Input**: Step 6 of the approved plan. Friends can talk: words, songs, or both, with "Seen", unread counts and a heads-up when a message arrives.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Talk to a friend (Priority: P1)

The Friends page's Inbox tab becomes Messages: my conversations, the latest first, each
with the last message and how many I haven't read. People I follow and haven't talked
to are above them, to start one. A profile has a Message button.

**Independent Test**: Ana sends "Boa! Treina bem" to Bia; it shows in Bia's conversation.

**Acceptance Scenarios**:

1. **Given** a conversation, **When** I type and press Enter or Send, **Then** my message shows on the right in the accent color.
2. **Given** a song playing, **When** I press the music button, **Then** the song goes as a message, with what I typed under it, and a tap on it plays it.
3. **Given** someone who doesn't follow me and whom I don't follow, **When** I try to write to them, **Then** the server refuses and the page says who I can talk to.
4. **Given** a message of mine, **When** I tap it and press Delete for everyone, **Then** it goes for both of us.

---

### User Story 2 - Know it was seen, and what's new (Priority: P1)

Under my last message: "Seen" once they opened the conversation. Unread messages are
counted on the Messages tab, the Friends item in the sidebar and each conversation.

**Acceptance Scenarios**:

1. **Given** Bia opened our conversation, **Then** my last message says "Seen".
2. **Given** 1 unread message, **Then** the tab says "Messages · 1", the sidebar "Friends (1)", and the conversation has a red 1.
3. **Given** I open the conversation, **Then** the counts go back to none.

---

### User Story 3 - Messages arrive while the app is open (Priority: P1)

With the conversation open, a new message shows within seconds. Anywhere else in the
app, a toast says who wrote and what, within a minute.

**Acceptance Scenarios**:

1. **Given** the conversation with Bia is open, **When** Bia sends one, **Then** it shows within about six seconds, and mine shows "Seen".
2. **Given** I'm on Home, **When** Bia sends one, **Then** "Bia T: Bora treinar amanhã?" shows in a toast.

### Edge Cases

- Songs sent from the share sheet were already messages: they show in the conversation, their note as the words.
- Blocking hides the conversation both ways.
- At most 20 messages a minute and 300 an hour.

## Requirements *(mandatory)*

- **FR-001**: Only people where one follows the other, and neither blocked the other, can talk.
- **FR-002**: Text in en-US, pt-BR and pt-PT.
- **FR-003**: Works with a finger, a mouse and a TV remote.
