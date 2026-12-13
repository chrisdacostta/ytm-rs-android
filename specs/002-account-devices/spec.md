# Feature Specification: One profile on every device

**Feature Branch**: `002-account-devices`
**Created**: 2026-12-13
**Status**: Implemented
**Input**: "If I signed in with my Google account on the PC or TV app, my numbers must be there."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Bring my profile with a code (Priority: P1)

Someone with a Friends profile on their phone opens Friends on the TV, picks "Use a code"
and sees six big digits. On the phone they open Friends › Profile › Devices, type the
digits, and the TV moves on by itself to the same profile: same friends, same feed.

**Why this priority**: works on every device, TV remotes included, with nothing to set up.

**Independent Test**: two installs; make a profile on one, show a code on the other, type
it on the first; the second shows the profile within a few seconds.

**Acceptance Scenarios**:

1. **Given** a device with no profile, **When** it asks for a code, **Then** it shows six digits and "Waiting…".
2. **Given** that code, **When** a device with a profile types it within 10 minutes, **Then** the new device joins that profile and both list each other under Devices.
3. **Given** a wrong or old code, **When** it's typed, **Then** "That code didn't work" shows and nothing changes.
4. **Given** a device that had its own profile, **When** it joins another and was the last device on it, **Then** its posts, follows, hearts and messages carry over to the profile it joined.

---

### User Story 2 - Sign in with Google (Priority: P2)

On a device that has the profile, "Connect Google account" ties a Google account to it.
On any other device, "Sign in with Google" brings that profile there.

**Why this priority**: what people expect, but needs a browser and the server's Google keys.

**Independent Test**: connect Google on one install; on a fresh install sign in with the
same Google account; it lands on the same profile.

**Acceptance Scenarios**:

1. **Given** a profile with no Google account, **When** the person signs in with Google, **Then** Profile shows "Google account connected".
2. **Given** a fresh device, **When** the person signs in with a Google account tied to a profile, **Then** the device joins that profile.
3. **Given** a fresh device and a Google account tied to no profile, **When** the person signs in, **Then** the app says so and the profile they create next is tied to it.

---

### User Story 3 - See and remove devices (Priority: P2)

Profile › Devices lists each device with its kind (phone, TV, computer), name and when it
was last used, marks "This device", and removes any other one.

**Independent Test**: join two devices, remove one from the other; it no longer has the profile.

### Edge Cases

- Someone tries codes at random: at most 10 tries an hour per profile, then "Too many at once".
- The page is left while waiting: the wait stops on Cancel or when the code expires.
- Google sign-in not set up on the server: the page in the browser says so; Cancel returns.
- Deleting the profile signs every device out (its devices go with it).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Each device keeps its own secret; the server maps it to a profile in `devices`.
- **FR-002**: A device without a profile MUST be able to show a 6-digit code valid for 10 minutes.
- **FR-003**: A device with a profile MUST be able to let the device showing a code in.
- **FR-004**: A profile MAY be tied to one Google account, by Google's stable id only (no email, no name).
- **FR-005**: Signing in with Google on a device MUST bring the profile tied to that Google account.
- **FR-006**: Profile › Devices MUST list devices and remove any but the current one.
- **FR-007**: Old app versions MUST keep working: every existing server function keeps its name and arguments.
- **FR-008**: Code guesses MUST be limited per profile.

### Key Entities

- **Device**: secret hash, profile, name, kind, last used.
- **Link code**: six digits, the device asking, when made, when approved.
- **Google sign-in**: a one-time state, the device asking, the result.

## Success Criteria *(mandatory)*

- **SC-001**: A TV joins a phone's profile in under 30 seconds from opening Friends.
- **SC-002**: No email, name or token from Google is stored; only its id for the person.

## Assumptions

- Google sign-in needs an OAuth client the owner creates in Google Cloud and sets as the
  `google-login` function's secrets in the Supabase dashboard; until then codes still work.
