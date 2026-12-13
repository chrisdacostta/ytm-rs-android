# Feature Specification: Pure black and white modes

**Feature Branch**: `001-flat-themes`
**Created**: 2026-12-13
**Status**: Implemented
**Input**: User description: "I want two new themes, a pure dark one and a white one."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Pure black (Priority: P1)

Someone with an OLED phone, or a TV in a dark room, picks Pure black. Every page is
true black, with no tinted or moving background behind it.

**Why this priority**: Black pixels are off on OLED screens, so it saves battery. It
also looks cleanest on a TV.

**Independent Test**: Settings › Appearance › Mode › Pure black. Then go through Home,
Explore, Library and Friends.

**Acceptance Scenarios**:

1. **Given** the Dark mode, **When** Pure black is picked, **Then** every page's background is #000000 and text stays readable.
2. **Given** Pure black, **When** the app restarts, **Then** it is still Pure black.

---

### User Story 2 - White (Priority: P1)

Someone who likes light apps picks White. Every page is plain white with dark text,
with no tint from the cover's color.

**Why this priority**: The existing Light mode keeps a trace of the theme's color. Some
people want plain white.

**Independent Test**: Settings › Appearance › Mode › White.

**Acceptance Scenarios**:

1. **Given** any mode, **When** White is picked, **Then** pages are #FFFFFF, text is near-black, and menus and cards are white or light gray.
2. **Given** White, **When** now playing opens, **Then** it stays dark over the cover, as it does in Light mode.

### Edge Cases

- What happens when a theme file is in use (Accent color › From file)? The file's colors win, as they do today.
- Text on accent-colored buttons keeps the color it already gets for its contrast.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Settings › Appearance › Mode MUST offer Pure black and White next to System, Light and Dark.
- **FR-002**: Pure black MUST draw pages as flat #000000, with surfaces and menus a step lighter.
- **FR-003**: White MUST draw pages as flat #FFFFFF, with near-black text.
- **FR-004**: The choice MUST be saved and restored like the other modes.
- **FR-005**: Labels MUST go through `tr!` (en-US, pt-BR, pt-PT, plus the main languages).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In both modes, main text has at least 7:1 contrast and secondary text at least 4.5:1.
- **SC-002**: Switching modes takes effect within one frame, with no restart.

## Assumptions

- Now playing keeps drawing over the cover art in every mode.
