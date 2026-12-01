<!--
  Paste everything below into the GitHub release description for v1.1.0.
  Replace YOUR_USERNAME and fill in the SHA-256:  Get-FileHash .\OxideLauncher-Setup-1.1.0.exe -Algorithm SHA256
  IMPORTANT: attach the installer to the release with a name like  OxideLauncher-Setup-1.1.0.exe
  (the in-app updater looks for a .exe with "Setup" in its name).
-->

# Oxide Launcher 1.1.0

New look details, a crash helper, and **automatic updates**.

## What's new

- **Automatic updates.** The launcher checks this GitHub page when it starts. When a newer release exists, a banner appears: press **Update now** and it downloads the installer, installs it and reopens by itself. No more visiting the releases page. You can also press **Check now** in Settings → Launcher, or turn the start-up check off.
- **Crash window.** If Minecraft closes with an error, a window shows the end of the log with **Copy log** (and **Copy crash report** when the game wrote one), plus a button to open the logs folder. Paste it straight into a bug report.
- **New logo.** A new glowing-cube logo, in the header, the window icon and the installer.
- **Minecraft block in the version box.** The version card now shows a generic Minecraft-style block.
- **Pixel font everywhere.** The whole interface uses a Minecraft-style pixel font.

## Download

| File | Size | SHA-256 |
|---|---|---|
| `OxideLauncher-Setup-1.1.0.exe` | TODO MB | `TODO` |

Upgrading from 1.0.x: just run the new installer (or let the old version update itself once it can see this release). Your accounts, worlds and mods are kept.

> **Windows SmartScreen** may show "unknown publisher" because the installer is not code-signed yet. Choose **More info, then Run anyway**.

## Known limitations

No Microsoft login yet (password-free accounts only). Forge needs Minecraft 1.12.2 or newer, NeoForge 1.20.2 or newer, and OptiFine must be downloaded by you.

## Something wrong?

[Open an issue](https://github.com/TanverAhmedSiam/Oxide-Launcher/issues/new) and attach the log from `%APPDATA%\OxideLauncher\logs`, or just paste what the crash window copied.
