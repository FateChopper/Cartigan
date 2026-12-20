# Release review · R351

The Quick panel now updates switches in place. Moving across groups cancels the previous page movement. Only the active page moves, and no repeated scroll is needed to focus controls. Ordinary settings toggles keep their focus without replaying the entrance.

An Android 10 test device exposed a crash while creating the keyboard. All six affected calls now check the Android version. Controller input and Android input-service state were checked before and after the fix.

For the device check, try Quick on both displays with a game running, verify controller focus on repeated menu changes and record frame pacing. Test volume in both directions and leave each keyboard idle before typing. See [the checklist](REQUIREMENTS.md) for outstanding tests.

The updater follows versioned GitHub prereleases. For each release, use a tag such as v0.0.2 and one matching APK such as Cartigan-0.0.2-Alpha-R351.apk. Increase both revision and Android version code. Verify the published asset digest and package signature. The same signing key is required for upgrades. Keep it outside the public project.
