# Cartigan Foldable Support Implementation Plan

> **Status:** Phases 1 & 2 implemented locally on `feature/foldables` (off `51d13a9`). Phase 3 (Thor QA device verification) next.

**Goal:** Make Cartigan adapt cleanly to foldable phones (folded single-screen, unfolded medium/expanded, book and tabletop dual-screen postures) without regressing the two-display AYN Thor.

**Architecture:** Cartigan separates two-physical-display mode (Thor: two `ScreenView` instances with `screen = 0, 1`, `App.alone == None`) from single-window mode (`ScreenView.BOTH = 2`, `App.alone == Some(Alone)`, rendered into one EGL surface by `bridge/draw.rs::draw_both` using `App::halves(now) -> Option<[Rect; 2]>`). Foldable support plugs into the single-window path via `cartigan-ui/src/fold.rs`, fed by `ScreenView.onSurfaceChanged` (sole source of truth for surface size), `Native.density` (runtime density updates), and Jetpack WindowManager `FoldingFeature` events converted into surface pixel coordinates.

## Global Constraints & Manifest Verification

- **No Thor regression:** When `Displays.other(this) != null` (two physical displays), `HomeActivity` uses two `ScreenView`s (`0` and `1`), `App.alone` stays `None`, `FoldPosture` never registers a WindowManager listener, and foldable split logic stays inactive.
- **No activity restart on fold/unfold:** Verified `rust/cartigan-android/AndroidManifest.xml` already declares `android:resizeableActivity="true"` and `android:configChanges="density|fontScale|keyboard|keyboardHidden|layoutDirection|locale|navigation|orientation|screenLayout|screenSize|smallestScreenSize|touchscreen|uiMode"` on `HomeActivity`. All fold/unfold/resize/density events are delivered at runtime without recreating the activity.
- **Cohesive themes:** `BookSplit` and `TabletopSplit` render `Screen::Upper` and `Screen::Lower` through the existing theme-driven drawers in their own non-overlapping viewports (never drawing across an occluding hinge). Hinge divider polish is deferred to UIUX Demon.
- **Script-based build (`WINDOW_SDK`):** `rust/cartigan-android/build.sh` uses `aapt2` + `javac` + `d8` (no Gradle). Prebuilt `androidx.window` 1.3.0 + `window-java` 1.3.0 + transitive JARs live outside git in `C:\Users\costi\.android\window-sdk\jars` (versions & SHA-256 recorded in `C:\Users\costi\.android\window-sdk\README.md`), matching `DISCORD_SDK`. When `WINDOW_SDK` is unset, `build.sh` compiles the no-op `stub/dev/thor/cartigan/FoldPosture.java`; when `WINDOW_SDK` is set to an invalid/empty path, `build.sh` fails clearly.

---

## Implemented (Phases 1 & 2)

- **Rust (`cartigan-ui/src/fold.rs`, `app.rs`, `alone.rs`, `draw.rs`):**
  - `SizeClass`, `WindowSizeClass` (width `<600 / 600..840 / >=840 dp`, height `<480 / 480..900 / >=900 dp`), `FoldOrientation`, `FoldState`, `Hinge` (including `separating`, `occluding`, surface-coordinate `bounds`), `Posture`, and `FoldLayout` (`SingleScreen`, `BookSplit`, `TabletopSplit`).
  - `App::set_density` and `App::set_hinge` (surface size comes solely from `Native.surfaceChanged` -> `stand_alone`; no double resizes).
  - `App::is_split()` & `App::is_alone()`: in `BookSplit` / `TabletopSplit`, both halves render as independent dual screens; `BookSplit` places Upper left / Lower right by default and honors `prefs.swap_screens`; `TabletopSplit` places Upper top / Lower bottom; `FLAT` / non-separating / compact falls back to single-window `alone` layout.
  - Hinge-aware `App::touch_alone`: maps touches into the containing logical screen's local coordinates and ignores touches inside an occluding hinge gap.
  - 10 unit tests in `fold::tests` covering breakpoints, posture derivation, layout choice, occluding vs non-occluding crease, swap, tabletop, FLAT fallback, touch routing & hinge gap, single-resize semantics, state preservation, and Thor isolation.
- **JNI & Java (`bridge/life.rs`, `bridge/draw.rs`, `Native.java`, `ScreenView.java`, `HomeActivity.java`, `window/.../FoldPosture.java`, `stub/.../FoldPosture.java`, `build.sh`):**
  - `Native.density(float)` and `Native.hinge(...)`.
  - `ScreenView.onSurfaceChanged` pushes `Native.density` before `Native.surfaceChanged` in `BOTH` mode; `HomeActivity.onConfigurationChanged` pushes only `Native.density` (never a size).
  - `FoldPosture` subscribes to `WindowInfoTrackerCallbackAdapter` in `onStart` / `arrange` (single-window mode only) and unsubscribes in `onStop` / `onDestroy` / two-display mode, subtracting `surface.getLocationInWindow` so hinge bounds are in surface coordinates (and re-converting on cutout shift via `relocate()`).

---

## Phase 3: Device Verification (Thor QA Copy, Under Shared Lock)

- Install QA APK (`dev.thor.cartigan.qa`, code 121) on Thor under `THOR_LOCK.txt`.
- Verify zero regression on Thor's two physical displays.
- Simulate folded/unfolded sizes and densities with `adb shell wm size` and `adb shell wm density`, verifying no activity restart, preserved selection/focus, and clean layout, then reset `wm size reset && wm density reset`.
