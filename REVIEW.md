# Cartigan 0.0.5 Alpha · R356 development checks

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
