# Feature Specification: moving around a TV with the remote

**Feature Branch**: `014-tv-navigation`
**Created**: 2026-12-13
**Status**: Implemented
**Input**: The owner, on a Fire TV: Settings can't be reached or scrolled, Down jumps
straight to the player, the screen is a little small, and the back, forward and reload
buttons are presses wasted on the way to the search box.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The highlight goes where the eye expects (Priority: P1)

**Acceptance Scenarios**:

1. **Given** the chips on Home, **When** I press Down from the last chip of a row, **Then** the highlight goes to the next row (even far to the left), not to the player bar under it.
2. **Given** the sidebar, **When** I press Down to its end, **Then** it scrolls and Settings is reached, after Switch profile.
3. **Given** Settings open, **When** I press the arrows, **Then** the highlight stays in Settings (not the player bar under it) and both its list and its page scroll with it.
4. **Given** a search just made, **When** I press any arrow, **Then** the first result is highlighted.

### User Story 2 - A bigger screen with fewer stops (Priority: P2)

**Acceptance Scenarios**:

1. **Given** a TV, **Then** the app is about 10% bigger than before (580 points tall), kept clear of the screen's edges.
2. **Given** a TV, **Then** the top bar has no back, forward or reload buttons: the remote's Back goes back.

## Requirements *(mandatory)*

- **FR-001**: Going a way, the next row (or column) that way comes first; in it, the control most in line.
- **FR-002**: On a TV the sidebar has no playlist list (they're on the Library page); its rows scroll.
- **FR-003**: Phones and computers are unchanged.
