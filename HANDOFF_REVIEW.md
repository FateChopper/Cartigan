# Review handoff

For a reviewer who did not write this code, ideally from another model family.

**Scope:** `rust/`. Start with `cartigan-ui/src/app.rs` (state), `cartigan-android/src/bridge.rs` (JNI) and `cartigan-android/java/dev/thor/cartigan/{HomeActivity,Launcher}.java`.

**What must hold:** see "Always" in `PROJECT_RULES.md`. Above all, an inserted game is never lost by accident.

**Please challenge**

1. `Launcher.repeatable` and `bringBack`: do the real emulators for the Thor come back to the running game? Dolphin, melonDS, Azahar and Eden first.
2. `App::withdraw`, `started` and `wanted`: any order of Home, launch and failure that loses the older game.
3. Games on both screens (`yielded` in `HomeActivity`). Only read, never run.
4. Memory during a game. Decoded pictures stay in the store, which is capped but not emptied.
5. PDF manuals are parsed in the Home process. A crash in Android's PDF code would close Home.
6. The first pull of a trigger may count twice on a controller that sends both keys and axes.

**Known gaps:** Peanuts can't be launched yet, there is one ROMs folder, and semgrep has not run.

Commands for every gate are in `rust/README.md`.
