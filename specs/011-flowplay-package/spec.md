# Feature Specification: flowplay 1.0, its own Android app

**Feature Branch**: `011-flowplay-package`
**Created**: 2026-12-13
**Status**: Implemented
**Input**: The owner asked for the package name to change to flowplay, as version 1, without
the old name, and noticed the TV launcher still showing the old red icon.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - flowplay is its own app (Priority: P1)

The Android app's ID becomes `com.flowplay.app` and its version 1.0. Android sees it as a new
app: a TV or phone launcher shows the flowplay icon and banner fresh, not one it kept for the
old app.

**Acceptance Scenarios**:

1. **Given** the old app installed, **When** it finds this release, **Then** it offers the update; installing it puts flowplay next to the old app, which can then be uninstalled.
2. **Given** a fresh install, **When** it opens, **Then** it's flowplay 1.0 with the flowplay theme and icon.
3. **Given** the releases page, **When** a build is published, **Then** it has `flowplay-<version>.apk`, `flowplay.apk`, and `ytm-rs-android.apk` (the name the site and older installs use), all the same file.

## Requirements *(mandatory)*

- **FR-001**: The Java package (`org.ytmrs.android`) stays, so the JNI symbols stay valid; only the application ID changes (aapt2 `--rename-manifest-package`).
- **FR-002**: Cargo.toml's version is 1.0.0, so the PC's versions (1.0.0.N) are newer than every 0.4.1.N.
- **FR-003**: versionCode keeps counting from the same base, above every earlier build.

## Not covered

- Moving data from the old app: Android keeps each app's data apart. Sign-in is done again; the social profile comes back through the account (Google or a code).
