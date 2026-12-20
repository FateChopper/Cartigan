# Release review · R352

On Chromium 74 the Wi-Fi icon in the previous release had a height of zero. Controller focus moved to the correct button, but its background matched the other rows. Older renderers now receive explicit dimensions and spacing. The highlight uses the same current control as the controller handler.

Each group remembers the last control for the lifetime of the open panel. Focus changes update only the outgoing and incoming controls. No new permissions, storage keys or services were added.

On the Thor, highlight Do Not Disturb and press Left, then Right. Verify focus returns to Do Not Disturb. Check again after visiting Console and Library through the side menu.

The updater follows versioned GitHub prereleases. For each release, use a tag such as v0.0.3 and one matching APK such as Cartigan-0.0.3-Alpha-R352.apk. Increase both revision and Android version code. Verify the published asset digest and package signature. The same signing key is required for upgrades. Keep it outside the public project.
