# Feature Specification: Moments, and reactions at a moment in a song

**Feature Branch**: `005-moments-marks`
**Created**: 2026-12-13
**Status**: Implemented
**Input**: Step 5 of the approved plan. People say where they're listening (gym, home, work, car, studying, party) and get a mix of what their friends play there. They can also react at a second of a song ("the beat comes in here!"), and their friends see it as the song gets there.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Say where I'm listening (Priority: P1)

At the top of the Friends feed, "Where are you listening?" shows six moments. Picking one
lights it and puts a small badge on my picture for six hours. Picking it again clears it.

**Independent Test**: pick Gym on one profile; the other profile's feed shows the badge on its picture.

**Acceptance Scenarios**:

1. **Given** no moment, **When** I pick Gym, **Then** the chip fills in the accent color and the mix for it opens under the chips.
2. **Given** Gym is picked, **When** I press it again, **Then** no chip is lit and the mix goes.
3. **Given** I picked a moment seven hours ago, **When** a friend opens my profile, **Then** there's no badge.

---

### User Story 2 - The friends' mix for a moment (Priority: P1)

Under the chips: who I follow is in that moment now ("Bia is here too"), and a card for the
friends' mix: the songs the people I follow (and I) played or shared in that moment in
the last 90 days, the songs most of them played first. Pressing it plays the mix.

**Acceptance Scenarios**:

1. **Given** Bia (whom I follow) played a song while in Gym, **When** I pick Gym, **Then** the mix has that song and says "1 song your friends played here".
2. **Given** nobody played anything in Car, **When** I pick Car, **Then** it says that what I play now goes into this mix.
3. **Given** I blocked someone, **When** I open a mix, **Then** nothing of theirs is in it.

---

### User Story 3 - React at a second of a song (Priority: P1)

While a song plays I can react at the second it's at: from the seek bar's right-click menu
(at the point clicked) on a computer, the "React here" pill under the phone's seek bar, or
the TV bar's ✨ button. A sheet asks for one of the five reactions and an optional note of
up to 80 characters, and lists mine on the song, to take back.

**Acceptance Scenarios**:

1. **Given** a song at 1:24, **When** I pick On fire, type "Que entrada!" and post, **Then** "Reaction added at 1:24" shows and the sheet lists it the next time.
2. **Given** a reaction of mine, **When** I press its ✕, **Then** it goes.
3. **Given** no Friends profile, **When** I open the sheet from the menu, **Then** it offers to create one.

---

### User Story 4 - See friends' reactions as the song plays (Priority: P1)

Every seek bar (computer, phone, Now playing, TV) shows a dot in the reaction's color at
each reaction from the people I follow and me. When the song gets to one, a bubble with
their picture, the reaction and their note shows over the player bar for four seconds.

**Acceptance Scenarios**:

1. **Given** Bia reacted Chills at 0:49 on a song, **When** I play it, **Then** a blue dot is on the seek bar at 0:49.
2. **Given** that song reaches 0:49, **Then** "Bia: Esse piano!!" shows with Bia's picture and the Chills sparkle, and goes four seconds later.
3. **Given** someone I don't follow reacted, **Then** I don't see it.

### Edge Cases

- At most 30 reactions in ten minutes; the eleventh on one song replaces my oldest there.
- A profile joined from another device brings its reactions along.
- Paused: no bubble.

## Requirements *(mandatory)*

- **FR-001**: The server keeps a moment for six hours and tags posts made meanwhile with it.
- **FR-002**: Mixes and reactions are only from people I follow and me, never anyone blocked either way.
- **FR-003**: Text is in en-US, pt-BR and pt-PT.
- **FR-004**: Works with a finger, a mouse and a TV remote.
