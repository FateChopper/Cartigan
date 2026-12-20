# 0.0.3 Alpha · Verification

## Quick panel

The R351 emulator screenshot showed several missing control icons and very little spacing between sidebar icons and labels. Running its packaged assets in desktop Chromium 74 reproduced the zero-height icons and the missing selected-row background.

The R352 APK passed all 12 control checks at 340 × 240, 440 × 384, 560 × 315, 800 × 480 and 960 × 540 in offline Chromium 74. The checks cover icon height, label spacing, row bounds, selected background, selected status and current header and footer outlines. The legacy suite also passed its scraping and cartridge checks.

Current Chromium exercised controller navigation through the packaged application assets. A, Start and Right restored the last control in a group. Twelve toggle actions used one tile query with no forced scroll. The packaged keyboard kept its draft through a simulated display swap. Single and paired previews passed the focus, folders, saved searches and recent games checks. Motion tests covered interruption and reduced motion.

## Release

The package passed signature, alignment, asset and manifest checks. It keeps the R351 certificate, Android application ID and Software updates menu. The version code increased from 372 to 373. Release feed and installer tests ran offline.

R352 was tested with desktop renderers and simulated Android inputs. A physical Thor test is still needed for dual displays, AYN firmware, volume haptics, live installation, and frame pacing at 120 Hz.

APK SHA-256

    81da41ef16b07bea4a8971ad33bfb6024016378730f90a50b90fa65cd06e32e5

Signing certificate SHA-256

    0c38c9592c98b973afaea4babbc863aaa6e967c7987e3c4e8c76810bcd3bf18d
