# Feature Specification: The same ranking on every device, with friends

**Feature Branch**: `003-synced-ranking`
**Created**: 2026-12-13
**Status**: Implemented
**Input**: "The ranking must show the same numbers in every app: if I signed in on the PC or TV, my numbers must be there." Plus profiles, search and followers, and better TV and PC screens.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - My numbers from every device (Priority: P1)

With a Friends profile, My Ranking adds up what every device on the profile played: the
phone, the TV and the computer show the same time, plays, top songs and artists.

**Why this priority**: it's the request as stated.

**Independent Test**: play on two devices joined to one profile; both show the sum.

**Acceptance Scenarios**:

1. **Given** a profile on two devices, **When** each plays songs, **Then** My Ranking on either shows both devices' time within 5 minutes of playing (at once on opening the page).
2. **Given** a device sends the same day again, **When** the server stores it, **Then** nothing counts twice.
3. **Given** no profile, **When** My Ranking opens, **Then** it shows this device's numbers and invites to make a profile.

---

### User Story 2 - Friends ranking (Priority: P1)

My Ranking lists me and the people I follow, by time listened in the period, with each
one's most played song. On a computer or TV wide enough, Friends shows this week's
ranking beside the feed.

**Independent Test**: follow someone who listened more; they're above me, with their top song.

**Acceptance Scenarios**:

1. **Given** I follow someone with "Show what I play" off, **Then** they're not in the ranking.
2. **Given** a wide window, **When** Friends opens, **Then** the week's ranking and suggestions sit beside the feed.

---

### User Story 3 - Profiles, followers, suggestions (Priority: P2)

Tapping a person (feed, ranking, search, lists) opens their profile: picture, counts,
"follows you", follow button, their week (time, top songs) and latest posts. My profile
lists my followers (follow back) and people followed by people I follow.

### Edge Cases

- Thousands of rows on the first send: sent 500 at a time.
- A device joins another profile: its listening goes with it.
- The page is open while new totals arrive: the numbers are fetched again.

## Requirements *(mandatory)*

- **FR-001**: Each device MUST send its day-by-day totals per song; resends overwrite.
- **FR-002**: My Ranking with a profile MUST show the server's sum over the profile's devices.
- **FR-003**: The friends' ranking MUST include only me and people I follow who show what they play.
- **FR-004**: A profile page MUST hide week and posts when the person doesn't show what they play.
- **FR-005**: Friends and My Ranking MUST keep a readable column on wide screens; Friends adds a side column at 1040 points and wider.
- **FR-006**: Visible text through `tr!` in en-US, pt-BR, pt-PT.

### Key Entities

- **Listen**: device, profile, day, song, seconds, plays.
- **Song**: id, title, artist, artist id, picture (public facts, shared).

## Success Criteria *(mandatory)*

- **SC-001**: Two devices on one profile show the same week time.
- **SC-002**: At most one upload every 5 minutes while playing.

## Assumptions

- Days are UTC days, as the device already counts them.
