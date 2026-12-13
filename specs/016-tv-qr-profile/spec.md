# Feature Specification: adding a TV profile with a QR code

**Feature Branch**: `016-tv-qr-profile`
**Created**: 2026-12-13
**Status**: Implemented
**Input**: The owner: "Add profile" on the TV opens Google's sign-in page, typed with the
remote, and it's ugly. It should be TV-style, with a QR code to scan that connects the
account without typing an email or a password.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Scan, sign in on the phone, done (Priority: P1)

**Acceptance Scenarios**:

1. **Given** "Who's listening?" on the TV, **When** I pick Add profile, **Then** a screen shows a QR code and three steps: scan, open in flowplay, sign in with Google on the phone.
2. **Given** that screen, **When** I scan the code with the phone's camera and open the link, **Then** flowplay opens on the phone, connects to the TV (without moving my music there) and starts Google's sign-in on the phone; the TV says the phone is connected.
3. **Given** the sign-in done on the phone, **Then** the TV gets the account, it becomes a profile, and the TV goes into the app with it.
4. **Given** no flowplay on the phone, **When** I open the link, **Then** the page offers to download it.
5. **Given** that screen, **When** I pick "Sign in on the TV instead", **Then** Google's sign-in opens on the TV as before; Back returns to the profiles.

## Requirements *(mandatory)*

- **FR-001**: The code holds `https://chrisdacostta.github.io/ytm-rs-android/tv/?a=<TV's IP>&n=<TV's name>`. The page opens `ytm-rs://tv?a=…&n=…`, which flowplay on Android takes (intent filter), as does a computer's.
- **FR-002**: The sign-in made on the phone is one for the TV alone, handed over as "Use my account on the TV" does; the phone keeps none of it.
- **FR-003**: With no network address, the code's place says to connect the TV to Wi-Fi.
