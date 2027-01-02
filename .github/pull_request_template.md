## What changes

<!-- Describe the change and what the user will notice. -->

## Related issue

<!-- Closes #... or "None". -->

## Testing

- Device:
- Android version:
- Cartigan version:
- Screen setup: <!-- single screen / dual screen / foldable -->
- Emulator involved: <!-- or "none" -->
- How tested: <!-- physical device, Android emulator, or browser preview -->

<!-- Attach screenshots of the affected screens for visual changes. -->

## Checklist

- [ ] The pull request targets the current `integration/X.Y` branch.
- [ ] From `rust/`: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, or are not applicable.
- [ ] `rust/parity/run.py` passes if the library code changed.
- [ ] Single-screen and dual-screen layouts were checked for UI changes.
- [ ] ROM and ES-DE folders remain unchanged, and Home and game state still work.
- [ ] No keys, account details, device data, APKs or build output are included.
- [ ] Documentation and any changelog entry are updated where needed.
