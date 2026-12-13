# Feature Specification: a phone connected to a TV stays the app, with a remote

**Feature Branch**: `015-tv-phone-remote`
**Created**: 2026-12-13
**Status**: Implemented
**Input**: The owner: once the phone is connected to the TV, the sheet of what's playing
stays in the way. The phone should be the normal app, for searching and picking; the TV
button turns green, and tapping it shows the TV it's connected to, Disconnect, and a
small remote on the phone, which types the TV's searches too. The TV's own remote keeps
working: either one alone is enough.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Connect and carry on (Priority: P1)

**Acceptance Scenarios**:

1. **Given** the TV sheet on a phone, **When** I pick a TV, **Then** the sheet closes, a "Connecting to …" note shows, and the TV button turns green.
2. **Given** connected, **When** I search and tap songs, **Then** they play on the TV, as before.
3. **Given** connected, **When** I tap the green button, **Then** a sheet shows "Connected to <TV>" with Disconnect at the top, what's playing with its buttons, and a remote.

### User Story 2 - The remote (Priority: P1)

**Acceptance Scenarios**:

1. **Given** the remote, **When** I press an arrow or OK, **Then** the TV's highlight moves or the highlighted control is pressed, as with the TV's own remote.
2. **Given** the remote, **When** I press Back, **Then** the TV goes back as with its remote's Back; Home closes what's open and goes to Home.
3. **Given** the remote, **When** I type in its search box, **Then** the TV's search keyboard opens with the text as I type it, with suggestions; Search shows the results on the TV.
4. **Given** the phone's remote, **Then** the TV's own remote goes on working too: either one alone is enough.

### User Story 3 - From a computer too (Priority: P2)

**Acceptance Scenarios**:

1. **Given** a computer, **Then** the top bar has the TV button beside the account; it works as on a phone, and the player bar shows what the TV plays while connected.

## Requirements *(mandatory)*

- **FR-001**: New commands: `press` with the key (`up`, `down`, `left`, `right`, `ok`, `back`, `home`), and `type` with the text and whether to search it. A TV that doesn't know them ignores them.
- **FR-002**: The green is the same on every platform, and only while a connection is open.
