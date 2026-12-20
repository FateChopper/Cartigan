# 0.0.1 Alpha · Verification

The R350 package passed Android manifest, alignment, asset and v3 signature checks. The signed APK contains the Software updates menu, feed, downloader and installer. The offline update tests exercised 52 mocked requests. Installer tests covered 19 rejection cases.

Earlier tests included a single-screen Android 10 virtual device upgrade from R344 to an R348 candidate. The R350 build still needs a physical Thor check. Simulated frame timing does not measure device refresh, and a live update to a newer alpha still needs verification.

APK SHA-256

    f9d81d57111d6a59b055a3e2fd1eb99cf08f33d4d36e5631277738cd11bf531d

Signing certificate SHA-256

    0c38c9592c98b973afaea4babbc863aaa6e967c7987e3c4e8c76810bcd3bf18d
