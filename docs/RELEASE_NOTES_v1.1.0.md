<!--
  Paste everything below the line into the GitHub release description for v1.1.0.
  Before publishing:
    1. Create the release with the tag  v1.1.0  (the in-app updater compares this tag with the installed version).
    2. Attach the installer named  OxideLauncher-Setup-1.1.0.exe  (the updater looks for a .exe with "Setup" in its name).
    3. Fill in the size and SHA-256:  Get-FileHash .\OxideLauncher-Setup-1.1.0.exe -Algorithm SHA256
    4. If you already published 1.0.1, delete the section "Also new since 1.0.0".
-->

# Oxide Launcher 1.1.0

**The launcher now updates itself, helps when the game crashes, and has a fresh look.**

## What's new in 1.1.0

- **Automatic updates.** When you open the launcher, it checks this page for a newer release. If there is one, a banner appears: press **Update now** and it downloads the installer, installs it and reopens. You never need to visit the releases page again. You can also press **Check now** or switch the start-up check off in Settings → Launcher.
- **Crash window.** If Minecraft closes with an error, a window shows the end of the log with a one-click **Copy log** button (and **Copy crash report** when the game wrote one). Paste it into a bug report, or send it to a friend who is helping you.
- **New logo.** A glowing-cube logo in the header, the window icon, the taskbar and the installer.
- **Minecraft block in the version box.** The version card now shows a Minecraft-style block.
- **Pixel font.** The whole interface now uses a Minecraft-style pixel font.

## Also new since 1.0.0

- **Starts where you left off.** The launcher opens on the version and type you played last.
- **Green ticks.** Installed versions get a green tick in the Version and Type lists, and appear first.
- **Works offline.** Installed versions load instantly from your PC, even without internet.
- **Java is picked automatically.** The right Java is chosen for every game version, and downloaded once if it is missing. No manual choice needed.
- **No account? It helps.** Press Play without an account and a window asks you to create one, then starts the game.
- Faster mod-loader checks and clearer messages when something needs the internet.

## Download

| File | Size | SHA-256 |
|---|---|---|
| `OxideLauncher-Setup-1.1.0.exe` | TODO MB | `TODO` |

Run the installer. No administrator rights and no separate Java are needed. Your accounts, worlds and mods are kept.

> **Upgrading from 1.0.x:** older versions don't have the updater, so install 1.1.0 by hand this one time. After that, updates arrive by themselves.
>
> **Windows SmartScreen** may say "unknown publisher" because the installer isn't code-signed yet. Choose **More info, then Run anyway**.

## Known limitations

- No Microsoft login yet. Password-free accounts work for singleplayer and offline-mode servers.
- Forge needs Minecraft 1.12.2 or newer, and NeoForge needs 1.20.2 or newer.
- OptiFine must be downloaded by you. Its website doesn't allow automatic downloads.
- Data packs and modpack import are not included yet.

## Something wrong?

[Open an issue](https://github.com/TanverAhmedSiam/Oxide-Launcher/issues/new) and paste what **Copy log** gave you, or attach the files from `%APPDATA%\OxideLauncher\logs`. Please mention your Windows version and the Minecraft version you tried.

## License

Oxide Launcher is free software under the **AGPL-3.0**. The source for this release is in the repository at the `v1.1.0` tag. It is an independent project and is not affiliated with Mojang Studios, Microsoft, OptiFine, Modrinth, CurseForge or the Forge, NeoForge, Fabric and Quilt projects. "Minecraft" is a trademark of Mojang Studios.
