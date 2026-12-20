# Running the automated checks

Build the HTML and Android test APK as described in README.md. Install Python Playwright, Chromium, JDK 17, Node and the Android SDK tools. Set CHROME to the Chromium executable and ORG_JSON_JAR to your local org.json:json:20250517 jar. For the isolated Chromium 74 test follow tests/legacy/webview74.cjs and set NODE_PATH to the isolated node_modules directory.

Run python3 review/run.py from the project root, then python3 review/run.py apk, python3 tests/checklist.py and python3 tests/audio_render.py. See QA.md for limitations and physical tests.

The historical R354 log is retained only for comparison. See QA.md for R355 results and limitations.
