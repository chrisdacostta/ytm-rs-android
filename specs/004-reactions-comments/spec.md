# Feature Specification: Reactions, comments, blocking and reporting

**Feature Branch**: `004-reactions-comments`
**Created**: 2026-12-13
**Status**: Implemented
**Input**: Step 4 of the approved plan: each post gets named reactions ("Pura brasa", "No repeat", besides the heart) and comments with replies. A social network also needs blocking and reporting people, and hiding comments on what you posted.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - React with a name (Priority: P1)

Under a post, React opens a row of five reactions: Love it, On fire, On repeat, Chills,
Makes me dance. Picking one sets mine; picking it again takes it back. The post shows
which kinds people gave and how many.

**Independent Test**: react on one device; the count and my reaction show on another.

**Acceptance Scenarios**:

1. **Given** a post, **When** I pick On fire, **Then** the bar shows "On fire" in its color and the count goes up by one, at once.
2. **Given** I reacted, **When** I pick another kind, **Then** mine changes and the total stays the same.
3. **Given** an older app that only knows the heart, **When** it hearts a post, **Then** that counts as a Love it reaction.

---

### User Story 2 - Comments with replies (Priority: P1)

Comment opens the post as a page: the post, its comments, replies under the comment
they answer (one level), and a box to write at the bottom.

**Acceptance Scenarios**:

1. **Given** a post, **When** I send a comment, **Then** it shows at the end with "now".
2. **Given** a reply to a reply, **When** it's sent, **Then** it goes under the first comment, not deeper.
3. **Given** my comment, **When** I press Delete, **Then** it goes, with its replies.

---

### User Story 3 - Keep my posts clean (Priority: P1)

On my post, I can hide any comment. Hidden, only I and whoever wrote it still see it,
marked "Hidden from others".

---

### User Story 4 - Block and report (Priority: P1)

On someone's profile, Block (pressed twice, so a stray press doesn't block) and Report.
Report asks why (spam, harassment, hate, something else) and sends it in one press.
Comments can be reported too. My profile lists the people I blocked, with Unblock.

**Acceptance Scenarios**:

1. **Given** I block someone, **Then** the follows between us end; neither sees the other's posts, comments, profile, search result or suggestion; neither can follow, react to, comment on or message the other.
2. **Given** I unblock them, **Then** we can find each other again; the follows don't come back by themselves.
3. **Given** a report, **Then** it's stored for whoever looks after the service, and nobody can read it back from the app.

### Edge Cases

- A device joining another profile brings its reactions, comments, blocks and reports along.
- More than 30 comments in ten minutes, or 20 reports in a day, are refused ("too many").
- Comments are 1 to 500 characters.

## Requirements *(mandatory)*

- **FR-001**: One reaction per person per post, of five kinds.
- **FR-002**: Comments MUST be readable only by those who may see the post.
- **FR-003**: Blocking MUST work both ways in effect, whoever blocked.
- **FR-004**: Every new table MUST be reachable only through `social_*` functions that check the device's secret.
- **FR-005**: Everything on these screens MUST work with a remote: no hover-only or long-press-only actions.

## Success Criteria *(mandatory)*

- **SC-001**: Reacting shows on screen in the same frame, before the server answers.
- **SC-002**: The SQL scenario (react, change, reply to a reply, hide, block, try to follow, unblock, report) gives the expected result at each step.
