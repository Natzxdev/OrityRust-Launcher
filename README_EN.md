<p align="center">
  <img src="OrityRust/brand/logo_rust.png" alt="OrityRust Launcher" width="180">
</p>

# OrityRust Launcher

<p align="center"><a href="README.md">Bahasa Indonesia</a> · <b>English</b></p>

<!-- Copyright © 2026 Natzxdev (https://github.com/Natzxdev/OrityRust-Launcher) -->
> Forked from [Starling](https://github.com/starling-client/starling).

**OrityRust Launcher is the Rust edition of [Ority Launcher](https://github.com/Natzxdev/Ority-Launcher) (the Java one), by Natzxdev.** It is a lightweight, native port of Minecraft: Java Edition 26.3 to Android, with no JVM running the game: the game, its renderer and its launcher are written in Rust, with Vulkan graphics and touch controls you can edit.

> Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft. OrityRust Launcher contains no Minecraft code, assets or data: you need your own legally obtained copy of Minecraft: Java Edition 26.3.

## Features

- **A launcher before the game.** Profiles, each with its own worlds, mods and settings; a catalog of mods, resource packs and shader packs with category buttons and sorting; and your installed content, to turn on and off. Indonesian is chosen automatically.
- **Setup on the phone.** Sign in with your Microsoft account; the game's files come straight from Mojang and are prepared on the phone (a Java runtime is fetched just for that step and removed afterwards).
- **The game.** Singleplayer with vanilla world generation, mobs, villagers, raids, redstone, every command, the HUD and the recipe book, on saves in vanilla's format.
- **Touch controls.** Every action on screen with a layout you can move, resize and fade; Sneak as Hold or Toggle; MCPE and GoyControl presets, undo/redo and per-button sizes. Physical gamepads work too.
- **Bedrock inventory.** Items and your inventory side by side in creative, with a 2x2 crafting grid. On by default, switchable in Options.
- **Your name and skin.** Pick a name and a classic or slim skin from your files.
- **The phone's own keyboard** in chat, signs and books, with suggestions, swipe typing and clipboard.
- **Your files within reach.** Worlds, resource packs, shader packs, mods and screenshots live in an `OrityRust` folder on shared storage that any file manager opens.
- **Made for phones.** Settings picked per device on first start, resolution scale down to 25%, FPS limit, and a stats overlay for FPS, memory and temperature.
- **Resource packs and data packs**, including server resource packs.
- **Servers.** Offline-mode servers (behind a proxy such as Velocity too), chat, boss bars, signs and workstation menus.
- **Shader packs.** Iris and OptiFine packs such as Complementary, MakeUp, BSL, Photon and Bliss, translated on load, with an Auto profile and Shader Options.
- **Mods.** Content and WebAssembly mods (`.hmod`). See [docs/mods.md](OrityRust/docs/mods.md).
- **Diagnostics.** Local crash reports, Android exit history, optional CPU/GPU recordings and a diagnostic ZIP you can review before sharing.
- **Ority look.** An underwater default wallpaper or your own, frosted panels, and the *Ority Blue* theme by default, plus the other themes and a custom one.
- **Advanced Ority Settings.** Switches for water, lava, fire and portal animations, sun and moon, stars, beacon beams, name tags, paintings, item frames, armor stands and rain splashes.
- **About page.** Settings > About: author, project link, releases, libraries, licences, donation and WhatsApp channel. The changes of this version are in [CHANGELOG.md](CHANGELOG.md) ([Indonesia](CHANGELOG_ID.md)).
- **Free and open.** No ads, no payments, no telemetry. Donations are a plain link.

## Requirements

Android 8 or newer, a compatible graphics driver and about 2 GB of free space. See [Android architectures](OrityRust/docs/android-armv7.md) for ABI and GPU limits. Releases are built for ARM64, ARMv7, x86 and x86_64: install the one matching your device.

## Download

Get the APK from the [releases page](https://github.com/Natzxdev/OrityRust-Launcher/releases). Already installed? Tap **Update** inside the app.

## Microsoft sign-in (Microsoft Entra)

OrityRust Launcher signs you in with its own Microsoft Entra application (device-code flow), then checks that the account owns Minecraft: Java Edition. To build your own copy with sign-in:

1. In Microsoft Entra, register an application: supported accounts *Personal Microsoft accounts* (or personal plus organisational), **Authentication > Allow public client flows = Yes**, delegated permissions `XboxLive.signin` and `offline_access`.
2. Set its Application (client) ID as `ORITY_ENTRA_CLIENT_ID` when building (or in the environment when running).
3. For GitHub Actions builds, add it as a repository secret or variable named `ORITY_ENTRA_CLIENT_ID`. It is the application ID, not a client secret.
4. Minecraft's services only accept applications Mojang has approved; request that through Mojang's official form.

Saved Microsoft, Ely.by and offline profiles are managed from the account button, see [Android accounts](OrityRust/docs/android-accounts.md).

## Build from source

Requirements: Rust 1.95 or newer with the `aarch64-linux-android` target, [cargo-ndk](https://github.com/bbqsrc/cargo-ndk), the Android SDK (build-tools 35.0.0, platform 36, NDK r28c), JDK 25 and Python 3.

```sh
git clone https://github.com/Natzxdev/OrityRust-Launcher.git
cd OrityRust-Launcher/OrityRust
ORITY_ENTRA_CLIENT_ID=<your-client-id> python packaging/android/build_apk.py   # the APK lands in target/android/
```

The APK contains no game files; they are downloaded from Mojang's servers on the phone. Releases must be signed with your own release key.

## Contributing

OrityRust Launcher is built and maintained by Natzxdev only. Thank you for your interest and your kind offers of help, but **we are not accepting outside contributors, and pull requests will not be merged**, so please don't spend your time on one. You are welcome to use the code under the licence below, and to open an issue to report a bug or share feedback; we read what we can, though we can't promise a fix. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Credits

- **Natzxdev**: OrityRust Launcher, its look and its launcher.
- **[Starling](https://github.com/starling-client/starling)** by JuanLuci and Vasysik: the project this was forked from.
- **[Horizon](https://github.com/ludovic111/horizon)** by Ludovic Marie: the Rust game engine underneath (MIT).
- [Modrinth](https://modrinth.com) for the resource pack and shader catalog.
- Third-party credits and licences: [Third-party notices](THIRD_PARTY_NOTICES.md).

## Support

OrityRust Launcher is free. If you like it, [a donation](https://sociabuzz.com/natzxdev/tribe) helps keep it updated.

## Licence

> Required Notice: Copyright (c) 2026 Natzxdev (https://github.com/Natzxdev) - OrityRust Launcher (https://github.com/Natzxdev/OrityRust-Launcher)  
> Required Notice: Copyright The Starling contributors (https://github.com/starling-client/starling)

Copyright © 2026 Natzxdev (https://github.com/Natzxdev). A fork of Starling, under the [PolyForm Shield licence with the Starling Additional Terms](LICENSE). Code published before that change, Horizon's included, stays under its MIT licence. Files we changed carry a modification notice in their header; files we wrote ourselves are Copyright © Natzxdev. This fork is open and free, has its own identity, icon, sign-in and update service, and is not an official Starling product.

### Forks and redistributions

Any fork, redistribution, or derivative work based on OrityRust Launcher must:

- Keep the two `Required Notice:` lines above intact, including the name **Natzxdev**, https://github.com/Natzxdev, and https://github.com/Natzxdev/OrityRust-Launcher.
- State that it is based on OrityRust Launcher and Starling, with links to both repositories.
- Include a copy of or link to the [LICENSE](LICENSE) file and follow the Starling Additional Terms.

Removing or altering the `Required Notice:` lines is a violation of the PolyForm Shield License 1.0.0 and terminates the violator's licence.
