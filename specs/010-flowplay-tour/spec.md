# Feature Specification: the flowplay tour

**Feature Branch**: `010-flowplay-tour`
**Created**: 2026-12-13
**Status**: Implemented
**Input**: The owner asked for a short presentation: "we have a new look", the new name, and the
social side, on phone, TV and PC.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See what's new, once (Priority: P1)

After the update, the app opens on a full-screen tour in the brand's colors: "We have a new
look" with the symbol and the name, then the new look, the feed and reactions, moments,
reacting at a moment in a song, chat, and My Ranking. Each step shows a phone screen of the
app with a finger tapping where it matters.

**Acceptance Scenarios**:

1. **Given** someone who used the app before, **When** they open it after the update, **Then** the tour shows once; Skip or Let's go closes it for good.
2. **Given** a phone, **When** I swipe sideways or tap Next/Back, **Then** the step changes, sliding in from that side.
3. **Given** a TV, **When** the tour opens, **Then** the remote's highlight is on Next, and the arrows move between Back, Next and Skip.
4. **Given** a computer, **When** I press → / Enter or ←, **Then** the step changes; Esc closes it.
5. **Given** a fresh phone install, **When** the welcome is answered, **Then** the tour doesn't show (nothing is new to them).
6. **Given** Settings › About, **When** I press Show on "flowplay tour", **Then** it opens again.

## Requirements *(mandatory)*

- **FR-001**: Wide screens put the words on the left and the phone on the right; tall ones the phone above the words.
- **FR-002**: An OK press already on its way when the tour opens (a TV's wall) is ignored for the first 0.6 s.
- **FR-003**: On a phone, the old "What's new" list waits for the tour and is marked seen with it.
