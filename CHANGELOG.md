# Changelog

Notable changes to this project are recorded here. The project has no numbered releases, so entries are dated.

## 2026-12-19: f64 revision

### Added

- **Click to center:** a left click centers the view on that point.
- **Keyboard zoom:** <kbd>+</kbd> and <kbd>-</kbd> (and their numpad keys) zoom in and out 2× per press.
- **Reset:** <kbd>R</kbd> returns to the starting view.
- **Numpad panning:** numpad <kbd>4</kbd> <kbd>8</kbd> <kbd>6</kbd> <kbd>2</kbd> pan alongside the arrow keys.
- **Smooth coloring:** colors blend between iteration counts, removing the hard-edged bands.
- **Prebuilt executable:** a Windows x64 release build in the repository root.

### Changed

- **f64 precision:** the view now lives in its own f64 resource instead of Bevy's f32 camera, so the image stays sharp down to 2⁴⁰×.
- **Iteration cap:** it now starts at 200 and doubles every 10 zoom levels, so deep zooms no longer turn solid black.
- **Palette:** it now cycles every 64 iterations instead of stretching across the whole iteration cap, so colors stay vivid at any depth.
- **Starting view:** it is now centered on the set and slightly more zoomed in.

### Removed

- **Scroll-wheel zoom:** replaced by the zoom keys.
- **Frame-time logging:** no longer printed to the console.

### Fixed

- **Idle CPU use:** every pixel was recomputed every frame even when nothing moved, keeping about 3.9 cores busy on the test machine. The image is now redrawn only when the view changes, and idle use is down to about 0.4 cores (Bevy's own loop).
- **Unbounded zoom:** zooming far enough broke the image into blocks of identical pixels. Zoom is now limited to between 2⁻³× and 2⁴⁰×.
- **Resizable window:** resizing only added grey borders around the fixed-size image, so the window is no longer resizable.
- **Console window:** launching the release build on Windows also opened a console window. Release builds now open only the app window.

## 2024-04-22: original version

- Real-time explorer built on Bevy, with f32 precision, rendered in parallel with rayon.
- Zoom with the scroll wheel and pan with the arrow keys.
- Fixed cap of 50 iterations at every zoom depth.
- Gradient palette stretched across the iteration cap.
