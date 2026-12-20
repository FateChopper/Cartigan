# 0.0.2 Alpha · Verification

## Android

An Android 10 x86 emulator with a single 800 × 480 screen upgraded from 0.0.1 to the 0.0.2 test build and kept Cartigan selected as the Android input method. Opening Settings search exposed a crash before typing. After the fix the keyboard stayed visible for 30 seconds and accepted additional controller input. Android reported continuous editor focus. Pressing B dismissed the keyboard and the search field contained the expected sample.

## Motion and input

- The signed APK passed manifest, alignment, asset, certificate and signature checks.
- The packaged web assets retained a search draft through a screen swap, pause and resume. Twelve Quick toggles reused one panel with one tile query and no forced scrolling. The left menu reached Library, Settings, Sleep and Home with a controller.
- With a 30-card page, the measured animation timelines were 215 ms for Glide, 288 ms for Fan and 270 ms for Ripple and Unfold. Tests checked interruption and reduced motion. These durations are animation settings. Frame pacing still needs physical hardware.
- Rocker tests covered holding and release, calls, screen lock, limits, repeats, duplicate suppression and 672,000 meter bar positions.
- The APK includes Software updates, the GitHub feed, downloader and installer. Offline checks exercised 54 mocked requests and 19 blocked installer cases.

## Still to verify

Check the physical AYN key and volume rocker, dual displays, HDMI, haptics, actual 120 Hz pacing, firmware behavior and an on-device GitHub update. The software emulator cannot measure those.

APK SHA-256

    5cb8db022b64ee3026fec0c99e034aa3a97ea255a7b54063e0a2e104224a891e

Signing certificate SHA-256

    0c38c9592c98b973afaea4babbc863aaa6e967c7987e3c4e8c76810bcd3bf18d
