<!-- One version only. Add every change of this version here; when the version changes, delete the entries and write the new version's. -->

# Changelog

## 0.0.2-beta

### New
- OrityPunchy (beta), a built-in first-person animation, off by default: the arm shows under held items, each kind of swing moves its own way, and hands follow walking, hits, swimming, sneaking, jumping and falling, and drop and roll when the held item changes. Hand and item size and position are adjustable, on the Files page and on the game's Mods page.
- Advanced Ority Settings has its own section with the Ority ring: Animations, Effects, Details, Rendering and Extras, with a switch for each particle effect and animation, All switches, and Biome Colors.

### Improved
- Catalog results and their pictures load faster.
- Phones on OpenGL ES update moving textures at 5 Hz, to spare the frame rate.
- Diagnostic ZIPs and the in-game credits use the OrityRust name; the Starling attribution is under About > Libraries.

### Fixed
- Fewer "isn't responding" popups while loading: touches are answered during it, with a turning spinner.
- Phones on OpenGL ES: blocks turning black after a second (occlusion culling is off there).
- Performance mode no longer cancels FPS Max.
- In-game animations switched off stay off after visiting the settings.
