<!-- One version only. Add every change of this version here; when the version changes, delete the entries and write the new version's. -->

# Changelog

## 0.0.2-beta

### New
- OrityPunchy, a built-in first-person animation: Coming Soon (switched off for now).
- Advanced Ority Settings has its own section with the Ority ring: Animations, Effects, Details, Rendering and Extras, with a switch for each particle effect and animation, All switches, and Biome Colors.

### Improved
- Catalog results and their pictures load faster.
- Loading screens show a straight filling bar.
- Phones on OpenGL ES update moving textures at 5 Hz, to spare the frame rate.
- Diagnostic ZIPs and the in-game credits use the OrityRust name; the Starling attribution is under About > Libraries.

### Fixed
- Fewer "isn't responding" popups while loading: touches are answered during it, and the launcher menu takes taps while its artwork loads.
- Catalog shaders the game can't draw yet (shader API 0.2) say so instead of failing to install.
- Phones on OpenGL ES: blocks turning black after a second (occlusion culling is off there).
- Performance mode no longer cancels FPS Max.
- In-game animations switched off stay off after visiting the settings.
