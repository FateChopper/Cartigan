# Cartigan release contract

Read this file, AUDIT_LOG.md and SWARM_STATUS.json on resume and after each major iteration. Use REQUIREMENTS.md and checklist.html as the full 153-item baseline. Never erase or downgrade an item. Record every regression, correction, test outcome, Git commit and release. The software history is distinct from acceptance on a real device. Evidence must match the tested files and platform.

## Identity and execution

Cartigan dev.thor.cartigan. Last signed development build R370, version 0.0.9-alpha, versionCode 391. Working draft R371, 0.0.9-alpha, code 392. R371 is a browser draft with a source snapshot. No R371 APK has been distributed. Last confirmed public alpha v0.0.8-alpha R366, commit 10e3736cd823751297d0ab29795a95a56e02f366. Keep the existing update identity and signer. No extra Review or Test releases. Keep 0.0.3 intact. Never publish key material, accounts, captured device data or recovery files. Preserve historical release references. Keep code, previews, checklist, version tags and binaries consistent. No final announcement until the complete gates below. Versioned GitHub commits may be made during iteration. Package the signed APK on official release with source, changelog, screenshots, setup instructions and a clean ignore list.

Target AYN Thor dual screen plus Android 8+ (API 26+) including low-RAM 2 GB handhelds and offline desktop/mobile HTML. Validate actual presentation, memory, thermal stability, 60/120 Hz pacing and input on hardware. Keep launcher controls internal. Show unavailable capability truthfully. Never misstate privileged Android permissions, simulated controls or timing estimates as device tests.

## Live task graph

The lead assigns individual repairs, integrates shared state and runs broad verification. Work in four specialist roles. Independent Sentinel rejects every failing or unsupported claim. Retry repairs and reverify the same signed revision. Keep building without routine prompts or interim reports. Only report release after all requirements pass.

1. UI and dual screen. Shared typography, colors, spacing, lighting, corners, depth, timing. Classic balanced Home and populated lower corners. Physical dimensional folders and unique system molds with printed beveled cases throughout flight, launch, insert, eject and play. Dark, Light, AMOLED only, animated 4K and reduced motion. Test Theme picker, finish, logo, date contrast, fonts, badges, clip, bleed, overlays, swap state, navigation, gallery, Select metadata, keyboard, setup, editable avatar, music room, browser, boot and charging. Exercise mirrored single store with no stale scene, safe origin/sandbox boundaries, zoom, Focus, grid, TV/theater, rotation, D-pad, sticks, shoulders, triggers, buttons, keyboard, touch, dialog B, Home and Return.
2. Audio, media and performance. Original score and tactile SFX. Web Audio unlock, autoplay, mute, gain, DSP, progress, duration, seeking, queue, cleanup and custom music. Test profiler exports, real display timing, storage/recovery, demos, races, layout, rAF, observers, memory well under 1 GB, bounded caches, offline operation.
3. Competitive compatibility. Preserve the full feature matrix in SWARM_STATUS.json. Include Android parity, integrations with real and disconnected accounts, offline privacy, graceful missing permissions, in-game shutdown and switch confirmation. No root or account required by default.
4. Sentinel. Independently attack malformed inputs and restores, rapid swaps, resize/orientation storms, interruption, muted/unmuted races, denial, CPU throttle, low RAM and missing devices. Independent runner must verify changes and attempt regressions. Record failures and reroute to owners. Never substitute snapshots for hardware measurements.

## Gates

Fully inspect Cartigan-R369-Dual.html including decoded embedded documents, SVG, CSS, JS, audio synthesis and other data payloads before final polish. Look for 70352423.html each window. Inspect it and its embedded content when available. If unavailable, log the gap and proceed with other work. Use virtual devices for simulated tests and reserve hardware claims for physical evidence. Keep line/offset provenance, issue log and verified repairs. Complete all legacy and new items. Require a clean independent verdict, successful signed installation/update on Thor, real service and emulator checks, verified QA and clean published version. No fabrication, implicit waivers or unsupported acceptance.

## Live revision site

Update the GitHub Pages progress site with each development revision. Publish play.html, the corresponding immutable playable revision, both screen captures, matching version links and the revision log together. Publish the latest signed development download with the corresponding preview. Keep official releases separate until the release gates pass. Test every revision link in the combined staging tree and after deployment. Never substitute an older preview for a missing build.

R370 has now been distributed as a signed development APK from the site at the user's request. Its version code 391, package and SHA-256 are fixed. Never replace this file with a different binary or reuse its version code. The next changed APK needs a strictly higher version code. Use the matching latest signed revision for site downloads. Keep the published R366 official release intact and retain the full acceptance gates for any new official tag.

## Scheduled alpha work

Continue once daily at 09:00 America/New_York in the existing cloud window. Preserve Classic by default and every requirement, acceptance scope, ID and note. Aim for 100 meaningful verified revisions when feasible. Stop advancing at R1000 final alpha. Never count drafts, QA permutations or housekeeping as releases. Preserve the separate newer dev.thor.cartigan.rust track and its site. For dev.thor.cartigan require certificate SHA-256 3293b5d462ff81188a72855ddb115fdd5b704fb0665dcc4c5f5ea5aeebe6d40b and code above 391. Keep the last signed links until a matched upgrade passes. Check for 70352423.html on resume. Continue if unavailable and explicitly record the gap. Only use original media. Keep progress on the site and hold announcements until all gates pass.

## Resume Classic

Fetch main and check for newer verified Classic work first. The December 28 browser checkpoint lives in development/r371/Cartigan-R371-Work-51405d2d.zip. Use the digest from the latest SWARM_STATUS.json and the published checksum. Extract into a new directory, then overlay the three newer state files from main. Preserve ce14d33c, df31d330, 0cc57cc5 and earlier archives. Rebuild with the README commands and verify all hashes including the isolated web entry. Use the full 155-group log from one export for acceptance, with the existing timeouts. Preserve the R370 signed download on Home, Preview and Progress. Keep Classic independent of the Rust line. Do not change the schedule or distribute signing material.

## Pending seating fix

Restore 51405d2d, then verify and apply slot-hold-51405d2d.patch in a separate extraction before making further edits. Rebuild and compare Dual 318189cc with the proof hashes. Recheck missed slot frames under limited rendering, the Dark wallpaper interaction, and timing370 callback intervals and menu retention. Keep the original deadline. Recheck 70352423.html, continue the R369 audit, and require all 155 groups together. The patch and its proof are in development/r371. The source archive represents the published preview exactly. Never conflate the two. Use the later main audit record in preference to the one frozen inside the archive.
