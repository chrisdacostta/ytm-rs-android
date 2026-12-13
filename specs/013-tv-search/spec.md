# Feature Specification: searching on a TV with the remote

**Feature Branch**: `013-tv-search`
**Created**: 2026-12-13
**Status**: Implemented
**Input**: The owner, on a Fire TV: the search box does nothing, no keyboard shows, nothing
can be typed. It should be a TV-style keyboard run by the remote, not a phone's.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Type with the remote (Priority: P1)

On a TV, Search is the first item of the sidebar. It opens a keyboard over the whole screen:
what's typed across the top, the letters and digits six to a row, Space, Erase and Clear,
and a big Search button; the account's suggestions for what's typed show on the right.

**Acceptance Scenarios**:

1. **Given** a TV, **When** I pick Search in the sidebar (or the search box), **Then** the keyboard opens with the highlight on "a".
2. **Given** the keyboard, **When** I move with the arrows and press OK on keys, **Then** the letters show at the top and suggestions follow a moment later.
3. **Given** text typed, **When** I press Search or a suggestion, **Then** the results open and the keyboard closes.
4. **Given** the keyboard, **When** I press Back, **Then** it closes and the highlight is back where it opened from.
5. **Given** a keyboard plugged into the TV, **When** I type, **Then** the text goes in; Backspace erases.

## Requirements *(mandatory)*

- **FR-001**: The system's own search dialog isn't used on a TV: some (Fire TV) never show a keyboard for it.
- **FR-002**: The keys fit the screen whatever its size: eight rows, as big as fit, up to 52 points.
- **FR-003**: A key highlighted is lime with dark text, as the brand's buttons are.

## Not covered

- Voice search from the remote: Alexa on a Fire TV only searches apps Amazon has a deal with. "Play X on flowplay" from Google's assistant works as before.
