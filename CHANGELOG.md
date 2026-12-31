<!-- One version only. Add every change of this version here; when the version changes, delete the entries and write the new version's. -->

# Changelog

## 0.0.2-beta.2

### New
- OrityRust's own mod store compiles native mods, one by one (arm64).
- OrityPunchy is listed among the mods as a bundled package (All Rights Reserved). It can be removed like any mod, and can't be turned on yet.
- Seven built-in mods, off until turned on and removable like any mod: Zoom (C), Freecam (F4), Fullbright, Dynamic Lights, Coordinates, No Break Particles and Inventory Sort.
- A **Set** button for Zoom (power, hold or toggle, smooth), Freecam (fly speed) and Coordinates (corner, facing).
- The in-game Mods page lists the built-in mods too, with their switch and Settings.
- Bigger sort buttons: chests get sort, columns, rows and take all, the inventory puts all back; the creative inventory has them too.
- A button in the content library restores removed built-in mods.
- The compile card is bigger and in the middle of the screen.

### Improved
- A mod that fails to compile is left out and turned off, and the card says why; the others still play.
- Mod builds reuse the game already built for your version.
- The Mods page no longer offers Modrinth (its mods are Java mods). Shaders and resource packs keep it.

### Fixed
- The launcher's opening logo no longer lingers when the phone is busy.
- Opening the app or pressing Play no longer gets stuck on phones that are slow to end the old process.
- Closing the game while it loads no longer switches graphics to OpenGL ES (much lower FPS). If yours already switched, set the graphics API back to Vulkan in Video Settings.
- In-game animations switched off in the Control Hub stay off.
- The download window's Hide and Downloading buttons respond.
