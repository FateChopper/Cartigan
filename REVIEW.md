# Cartigan 0.0.4 Alpha · R355 release checks

R355 combines both sets of changes under version **0.0.4-alpha**, Android version code **376**. The next iteration is **0.0.5**. This candidate was reconstructed from R354. The original signed R355 APK and signing keys were unavailable in this workspace.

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
