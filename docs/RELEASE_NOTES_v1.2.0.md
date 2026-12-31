<!--
  Paste everything below the line into the GitHub release description for v1.2.0.
  Before publishing:
    1. Create the release with the tag  v1.2.0  and attach  OxideLauncher-Setup-1.2.0.exe
    2. Fill in the size and SHA-256:  Get-FileHash .\OxideLauncher-Setup-1.2.0.exe -Algorithm SHA256
-->

# Oxide Launcher 1.2.0

**Account manager, version manager, data packs and modpack import, plus layout fixes.**

## What's new

- **Account manager.** Click **Account** to open a window where you can create, switch, rename and delete accounts.
- **Versions screen.** A new **Versions** button lists everything you have installed, with its size on disk. You can **Use** a version, **Repair** it (re-check and re-download anything missing), open its folder, or **Remove** it, keeping your worlds and mods or deleting them too.
- **Data packs.** Search and install data packs from Modrinth and CurseForge. Choose which world they go into and they are placed in that world's `datapacks` folder.
- **Modpack import.** Import Modrinth packs (`.mrpack`) and CurseForge packs (`.zip`, needs your CurseForge API key). The launcher installs the right Minecraft version and loader, downloads the pack's files, copies its settings and gives the pack its own game folder. Imported modpacks appear in the **Type** list and in the Versions screen.

## Fixed

- Text in the bottom toolbar buttons no longer spills out of its box. Labels now shrink to fit.
- The Mods screen no longer has a dead black bar in the middle that hid the mod description. Search results and file lists now sit in two even columns.

## Download

| File | Size | SHA-256 |
|---|---|---|
| `OxideLauncher-Setup-1.2.0.exe` | TODO MB | `TODO` |

If you already have 1.1.0 or newer, the launcher offers this update by itself. Otherwise run the installer; your accounts, worlds and mods are kept.

> **Windows SmartScreen** may say "unknown publisher" because the installer isn't code-signed yet. Choose **More info, then Run anyway**.

## Good to know

- **Renaming an account** changes your player ID, so singleplayer worlds treat you as a new player.
- **Modpacks that need a loader** share the loader profile with your other installs of the same Minecraft version, so importing one can replace your Forge, NeoForge, Fabric or Quilt build with the version the pack asks for.
- **CurseForge packs** can't include mods whose authors block downloads outside CurseForge. Those are skipped and listed after the import.
- No Microsoft login yet (password-free accounts only).

## Something wrong?

[Open an issue](https://github.com/TanverAhmedSiam/Oxide-Launcher/issues/new) and attach the log from `%APPDATA%\OxideLauncher\logs`, or paste what **Copy log** gives you after a crash.
