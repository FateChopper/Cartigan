# User systems and emulator suggestions

In the R370 Android development build, you can add a system folder and suggest installed players without rebuilding Cartigan. The browser preview has no Android package manager or ROM tree grants.

## Import a file

1. Save a UTF-8 JSON file using the format below. You can choose any filename. Keep it under 24 KiB.
2. Open **Settings → Games → Emulator defaults → System definitions → Choose systems JSON**. Select the file and inspect each row to see its folders, types and player IDs.
3. Choose **Apply rules** or **Replace saved rules**. B cancels the review. Applying replaces only the imported rules for the current profile on this device. It cancels an unfinished scan.
4. Rescan the ROM folder. For this example, put a cartridge such as `Orbit.p8` inside `pico8` or `ROMs/pico8`. Selecting the platform folder itself also works. You can keep subfolders within it.
5. Open **System definitions**, pick the system, then choose **Choose player**. Cartigan offers imported suggestions only for installed, visible launchers. Select one yourself. The package IDs in this example are placeholders. Replace them with IDs of compatible apps on your device.

```json
{
  "version": 1,
  "systems": [
    {
      "name": "PICO-8",
      "folders": ["pico8", "Pico-8"],
      "extensions": ["p8"],
      "packages": ["org.example.player"]
    },
    {
      "name": "GBA",
      "packages": ["org.example.alternate"]
    }
  ]
}
```

## Rules and limits

Each file holds 1 to 24 systems. New names and folder names use 2 to 32 letters A–Z, digits, spaces, underscores or hyphens and start and end with a letter or digit. Folder names match exactly apart from case. Aliases must be unique. Built-in folder aliases, Android, Peanuts Native and reserved library folders cannot be reassigned.

Each new system requires 1 to 4 folders and 1 to 12 lowercase file extensions without dots. Built-in detection runs first. For example, a GBA cartridge in the Pico-8 folder still belongs to GBA. For an existing system such as GBA, supply its exact Cartigan name and a package list only. Player suggestions do not affect automatic selection or overwrite existing per-game choices.

R370 accepts these extensions for additional systems.

```text
rom bin zip 7z cue chd iso m3u img cso nrg mdf pbp rvz gcz wia tgc
p8 tic dsk cas d88 xdf tap sna wad car crt
st msa lha hdf prg neo ch8 c8 sc8 xo8 jvc adl
nfd nhd hdi hdm d77 ssd dsd uef
swc fdi blorb z3 z4 z5 z6 z7 z8 zblorb gblorb
```

A package list is optional for a new system. If present it takes 1 to 6 Android package IDs up to 140 characters each. Use the existing core chooser for RetroArch. The importer rejects component names, commands, actions, scripts, external links and unknown fields. Cartigan checks an imported suggestion again before launching. A detected Android app might still lack support for the file type.

## Undo a change

Choose **System definitions → Remove saved rules → Remove rules** and rescan. Existing player selections, per-title overrides, original files and built-in routes stay intact. The cached library changes only after a scan. Check the scan review if titles disappear. To revert a replacement, import your previous JSON file again.

The confirmed copy stays in app-private storage for that profile on this device. Keep the original JSON if you move to another handheld or clear app data. Cartigan does not look for these rules in an SD profile, collect account details or contact a server to import them.
