# Cartigan 0.0.8 Alpha · R366

Cartigan 0.0.8 Alpha (R366) updates 0.0.7 in place. Both builds use dev.thor.cartigan and the same signing certificate. The new version code is 387.

The rotating cartridge now has twelve individual contacts and a ribbed grip. The folder gains a recessed face and a moving highlight. Reversing a folder preserves its shape when the game grid differs from Home. Flicks brake before returning, count changes settle the caption and the companion shadow follows the floating case. Music and profile views gain a spindle, rotating edge reflections and a raised medal lens.

Our [software results](VERIFICATION.md) map 41 host tests to 32 acceptance items. The checklist has 90 prior checks and 63 open tasks. The Cocoon-inspired redesign remains open. Rapid navigation can stutter when first opening a folder in the browser preview. The APK has not been installed on a physical Thor.

# Cartigan 0.0.7 Alpha · R365

Classic keeps its four corner actions and separate shortcut dock. Solid folders have larger symbols, inset counters and a distinct 3DS silhouette. In the default 4 × 3 Pearl grid the floating tab repeats the folder name. Tap it or drag down to close.

[Implementation plan](IMPLEMENTATION.md) covers all 62 open acceptance items. Open **Test R365** in [the checklist](checklist.html) to review the grid, grouping, transitions, shortcuts and physical controls. Expand **Implementation & checks** for the source file, procedure and evidence to record. Earlier backup IDs are preserved.

This build uses dev.thor.cartigan, code 386. Physical installation, input, display and audio still need a Thor.

# Cartigan 0.0.6 Alpha · R364

Classic remains the default. The folder has molded grip marks, darker counters and a revised landing synced to its sound. Details shows local cover art, hides private history and labels the cartridge return action. The Music room adds Saltglass, a two-part 6/8 score with a sailboat sleeve. Page, favorite and launch sounds have softer envelopes. Held navigation gets quieter while retaining tactile feedback. The standalone desktop preview adds a Music room shortcut and a remaining character count for session notes.

Tested on the host with Chromium, Firefox and Android build tools. The signed package uses dev.thor.cartigan, version code 385 and the 0.0.5 certificate. Physical Thor audio, input, display behavior and installation remain open.

# Cartigan R363 · Signed Alpha

Install Cartigan alongside Alpha 0.0.3. Each app keeps its own settings. Future updates use the 0.0.5 signing certificate. Testing on a physical Thor remains open. The published R352 client ignored the new channel in simulation. The new client accepted a simulated 0.0.6 update. The APK passed signature, alignment, manifest and asset checks.

# Cartigan R362 · Classic home

Classic opens first on desktop and mobile. The folder, its count on the upper display and the simulated stick lighting share a tint. On the lower screen, the selection has corners and a filled name. Four shortcuts share a pearl strip, with a label above the selected shortcut. Phone controls have a separate row for finishes.

Check the 320 and 390 pixel layouts with the Classic test. The grid suite also checks eight lower screen sizes and verifies that the spacing is stable. LED behavior on a physical handheld remains unverified.

# Cartigan R361 · Interaction review

The upper screen and recent tile use one still from the game renderer. A smaller car leaves space for the game title and rotating cartridge. The dock follows the cover grid edges. On wide displays, view controls sit on the left and simulated device controls sit on the right. The analog rings use the selected slot’s accent in the browser preview.

Check the transition from Showcase to the race and back with both pointer and keyboard input. Pause before editing a note. After returning, check the selection and goal badge. Check the first input after dimming separately from ordinary navigation. Physical controller routing, real LEDs and refresh behavior still need device tests.

## Earlier review

The R359 checklist supplies the ten references and the questions below. The original review archive was unavailable. These checks describe Cartigan and the remaining device work. The supplied Wii U and 3DS menu references guide spacing, the selected game prompt and the two-screen relationship.

| Project | Design check | Cartigan coverage |
| --- | --- | --- |
| [Cocoon](https://github.com/KansoMirai/CocoonFE/releases) | Compare the gap beneath the dock at Home and during play. | Classic folders and the four shortcuts share the lower screen. Compact game controls have their own view. |
| [iiSU](https://github.com/iisu-network/iiSU/releases) | Check controller focus after returning from a game or swapping displays. | The folder and game focus tests cover return to the library. Test actual controller events across both displays on device. |
| [NeoStation](https://github.com/misobadev/neostation-frontend/releases) | Keep the library intact when storage disconnects. | Removable storage and reconnection still require an Android device with imported games. |
| [Tandem](https://github.com/ZahakJ/tandem) | Open a manual or note below without disturbing the game above. | The manual and notes open in the lower preview. The upper selection stays in place. |
| [ZNeko Launcher](https://github.com/zneko-org/zneko-launcher) | Compare grid and physical views with both touch and controller input. | The browser checks cover pointer gestures and directional navigation. Direct hardware input remains open. |
| [ES-DE](https://es-de.org/) | Check how easily a player can find a game and its manual with a controller. | The demo manual and goals follow the current selection. Verify imported manuals separately. |
| [slot. for Android](https://github.com/Baggio94/slot-for-android/releases) | Follow the selected cartridge from shelf to launch. | The preview follows the selected cover through the folder transition. A native emulator handoff requires a device. |
| [GammaOS Nano](https://wiki.gammaos.net/theme-3ds) | Keep quick controls separate when changing the number of rows. | The AYN controls stay on the upper preview. The lower library supports custom row counts. |
| [WatermelonDS](https://github.com/SapphireRhodonite/WatermelonDS/releases) | Preview a layout change before saving the display assignment. | Swap screens interrupts an active timing capture and flags the partial report. Check Android assignments separately. |
| [Thor Wayfinder](https://github.com/Thor-Wayfinder/thor-wayfinder/releases) | Check where the controller sends input while the AYN panel is open. | The six simulated AYN actions accept directional input. Hardware interception remains open. |

The Android port of slot. is separate from the [original project](https://slot-cfw.fyi/).

## Showcase in R360

The [two iiSU reference images](https://www.reddit.com/r/iiSU/comments/1yllzud/christmas_iisu/) informed the wide Continue tile, shared square size, consistent spacing, centered dock and full-screen artwork. The [Zakuroishi interface post](https://www.reddit.com/r/EmulationOnAndroid/comments/1ypimy1/zakuroishi_a_3ds_emulator_for_android_built_on/) informed the hinge motion and LED. Cartigan uses its own artwork, interface and controls. Showcase runs inside the linked HTML preview.

## Earlier release checks

### Cartigan 0.0.5 Alpha · R356 development checks

R356 uses **0.0.5-alpha**, Android version code **377**. The previous candidate is R355, code 376. The public Alpha baseline is R352, code 373. Keep the original Alpha package and signing key across all three. Check the latest published Alpha before distribution and retain the user’s existing app data.

| Android package | Purpose | Update channel |
| --- | --- | --- |
| `dev.thor.cartigantest` | Separate Cartigan Test installation | Disabled |
| `dev.thor.cartiganreview353` | Existing Review installations | Review prereleases with the original Review signer |
| `dev.thor.cartiganpreview316` | Existing Alpha installations | Alpha prereleases with the original Alpha signer |

## Before publishing

1. Build from the reviewed source and run the [test plan](QA.md). Check the Android package, version code and label in the finished APK. Check its signature with `apksigner verify --verbose --print-certs` and compare the certificate to the intended installation.
2. Treat a new test key as an independent install. Keep any test APK outside the Alpha and Review updater feeds. Publishing an in-place update requires a compatible package and signing certificate, a higher version code and the correct release channel.
3. Calculate SHA-256 from the final artifacts. Confirm the installation ZIP contains the identical signed APK. Verify the download from a signed-out session. Exclude signing keys, local configuration, games, user profiles and credentials from every archive.
4. Keep device, live service and upgrade checks open until their results have been recorded. Test cancellation, permission refusal, interrupted downloads and return to the original app on a physical device.

The checklist retains historical results by revision. An earlier build’s checksum or test result provides no evidence about the bytes in this reconstruction.
