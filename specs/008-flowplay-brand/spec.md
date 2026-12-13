# Feature Specification: flowplay name and icon

**Feature Branch**: `008-flowplay-brand`
**Created**: 2026-12-13
**Status**: Implemented
**Input**: The app is now called **flowplay** ("Play fluido"). The owner supplied the icon and the
brand sheet (`assets/brand/source/`). This part changes the name and the icon everywhere, on
phone, TV and PC. Colors and buttons come in a separate change.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The app is flowplay everywhere (Priority: P1)

The launcher, the TV row, the window title, the tray, the system media controls, the
notification, About and the welcome all say "flowplay", always lowercase.

**Acceptance Scenarios**:

1. **Given** the phone launcher, **When** I look for the app, **Then** it is "flowplay" with the lime play symbol on a dark rounded tile (an adaptive icon, so it takes the phone's shape).
2. **Given** an Android TV, **When** I look at the apps row, **Then** the banner shows the tile, the "flowplay" wordmark and "PLAY FLUIDO".
3. **Given** a song playing on the phone, **When** I pull down the notifications, **Then** the small icon is the play symbol.
4. **Given** the PC app, **When** I look at the sidebar or the phone header, **Then** the symbol and the "flowplay" lettering replace the old red logo and "Music".
5. **Given** a light appearance, **When** I look at the header, **Then** the lettering is dark and the symbol keeps its colors.

### Edge cases

- Internal names stay as they are, so nobody loses their data, settings or updates: the data
  folder, the `ytm-rs://` link scheme, the Android package, the log file names.
- "YT Music" stays where it names the service (the search tab, the "official" icon choice).

## Requirements *(mandatory)*

- **FR-001**: Every brand picture is made by `tools/brand_icons.py` from the two source files, so they can be remade.
- **FR-002**: The in-app symbol and lettering are pictures drawn from `assets/brand/`, mipmapped so they stay smooth when small.
- **FR-003**: The icon is never recolored; only the lettering takes the text color.
