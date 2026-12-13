# Feature Specification: flowplay colors and buttons

**Feature Branch**: `009-flowplay-colors`
**Created**: 2026-12-13
**Status**: Implemented
**Input**: The second half of the flowplay rebrand (the first is `008-flowplay-brand`): the brand
sheet's colors and buttons, on phone, TV and PC.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The app looks like flowplay (Priority: P1)

A new default theme, **flowplay**: deep navy pages (#08111F) with a soft cyan wash at the top,
lime (#C6FF3D) controls, sliders and selection, and rounded corners throughout.

**Acceptance Scenarios**:

1. **Given** the app on the old default look, **When** it updates, **Then** it opens in flowplay, once; the old look stays in the list as "Original".
2. **Given** someone who picked another theme, **When** the app updates, **Then** their theme is kept.
3. **Given** the play button (bar, phone now playing, TV bar, Home's "Pick up"), **When** I look at it, **Then** it is filled lime → green → cyan, with a dark (#111827) glyph, never white.
4. **Given** the light appearance, **When** I look at the pages, **Then** they are #F5F7FA with the brand green (#39E65C, darkened only as far as reading needs) in place of the lime.
5. **Given** an accent of my own (Settings › Appearance), **When** I look at the buttons, **Then** they are filled flat in my color: the gradient belongs to the theme's own accent.

## Requirements *(mandatory)*

- **FR-001**: Themes can give main buttons a gradient (`app.controls.gradient`) and a light-mode accent (`accent_light`). No code looks at a theme's id.
- **FR-002**: Text and glyphs on a filled accent use #111827 when dark reads better than white.
