# Feature Specification: the TV opens like a streaming app

**Feature Branch**: `012-tv-opening`
**Created**: 2026-12-13
**Status**: Implemented
**Input**: The owner, testing on a TV: the "Ready to play / press OK to browse" screen should
go; the app should open with an animated flowplay logo, "Netflix style", and go straight to
the profiles, where a new profile can be made.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Opening, then "Who's listening?" (Priority: P1)

The TV app opens on the brand's navy with soft waves: the symbol comes in with a glow and a
ripple, the name slides out beside it, "Play fluido" under them, and it all grows towards the
viewer and fades into "Who's listening?". OK skips the opening.

**Acceptance Scenarios**:

1. **Given** a TV, **When** the app opens, **Then** the opening plays for about 3 s and "Who's listening?" follows, every time.
2. **Given** no profiles yet, **When** the picker shows, **Then** it has Guest and Add profile, with the remote's highlight on one.
3. **Given** the picker, **When** a profile or Guest is picked, **Then** the app opens.
4. **Given** a phone on the same Wi-Fi, **When** it sends music, **Then** the TV goes into the app and plays it, from the opening or the picker.
5. **Given** an update, **When** the picker shows, **Then** a pill at the top right says so and ▲ installs it.

## Requirements *(mandatory)*

- **FR-001**: The opening and the picker use the brand's colours whatever the theme; the remote's highlight is lime.
- **FR-002**: The picker's footer says how to play from a phone (with this TV's name), or which phones are connected.
- **FR-003**: A phone or tablet set to act as a TV has "Exit TV mode" on the picker.
