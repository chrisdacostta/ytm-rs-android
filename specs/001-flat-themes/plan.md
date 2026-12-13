# Implementation Plan: Pure black and white modes

**Branch**: `001-flat-themes` | **Date**: 2026-12-13 | **Spec**: [spec.md](./spec.md)

## Summary

Two more values for the appearance mode. Each one supplies a fixed set of colors through
the theme-file mechanism (`theme::set_file_theme`), which already turns pages into one
flat color and recolors surfaces, menus and text. No new drawing code.

## Technical Context

**Language/Version**: Rust (edition 2024), egui 0.37
**Primary Dependencies**: egui/eframe (vendored)
**Storage**: eframe storage key `appearance` (`black`, `white`)
**Testing**: `cargo test` (unit test in `src/theme.rs`)
**Target Platform**: Android phone and TV, Windows, macOS, Linux
**Project Type**: single native app
**Performance Goals**: no extra work per frame (a flat background is cheaper than the animated one)
**Constraints**: a theme file, when picked, keeps priority
**Scale/Scope**: 2 modes, 2 labels

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- I. One app, every screen: modes apply to every page, phone, PC and TV. ✅
- II. Fast on small devices: flat color, no shader. ✅
- III. People's data: nothing leaves the device. ✅
- IV. Text through translations: `ui-mode-black` and `ui-mode-white`. ✅
- V. Checked: unit test, plus a run of the app in each mode. ✅

## Project Structure

### Documentation (this feature)

```text
specs/001-flat-themes/
├── spec.md
├── plan.md
└── tasks.md
```

### Source Code (repository root)

```text
src/theme.rs        # Appearance::Black, Appearance::White, Appearance::colors()
src/ui/mod.rs       # file_theme(): a flat mode's colors when no theme file is picked
locales/*/window.ftl
```

**Structure Decision**: Extend `Appearance`. A preset would also change lyrics, layout and
now playing, and the person only asked for colors.

## Complexity Tracking

None.
