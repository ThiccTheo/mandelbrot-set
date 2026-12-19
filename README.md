# Mandelbrot Set Explorer

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust 1.76+](https://img.shields.io/badge/rust-1.76%2B-orange.svg)](https://www.rust-lang.org/)
[![Bevy 0.13](https://img.shields.io/badge/bevy-0.13-232326.svg)](https://bevyengine.org/)

**A real-time Mandelbrot set explorer in Rust that zooms to 2⁴⁰× (about 1.1 trillion×), with f64 precision and smooth coloring.**

![Four views of the Mandelbrot set: the whole set; rainbow seahorse spirals at 2⁴⁰×; a many-armed snowflake star at 2³³×; giant double spirals at 2¹⁸×](images/hero.png)

<p align="center"><sub>Left to right: the starting view, 2⁴⁰×, 2³³× and 2¹⁸× magnification.</sub></p>

## Features

- **Deep zoom:** the view is tracked in f64, so you can zoom 40 levels (2⁴⁰×) while staying clear of f64's precision limit.
- **Smooth coloring:** fractional escape counts blend the palette continuously, with no hard-edged bands.
- **Depth-independent palette:** colors repeat every 64 iterations, so deep views stay as vivid as shallow ones.
- **Adaptive detail:** the iteration cap grows with zoom depth, so the boundary stays sharp as you go deeper.
- **Multi-core rendering:** every pixel is computed in parallel with [rayon](https://github.com/rayon-rs/rayon), and only when the view changes.
- **Simple controls:** click to center, <kbd>+</kbd> and <kbd>-</kbd> to zoom, arrow keys to pan.

## Gallery

<table>
  <tr>
    <td><img src="images/demo.gif" height="240" alt="Animated zoom from the whole set, through a five-armed star, snowflake branches and rainbow rings, down to a tiny copy of the set"></td>
    <td><img src="images/elephant.png" height="240" alt="An elephant shape: a spiral body on the left and a long trunk curling up on the right, at about 900× magnification"></td>
    <td><img src="images/julia.png" height="240" alt="A diamond-shaped island of linked spirals glowing red on purple, at about 4 million× magnification"></td>
  </tr>
  <tr>
    <td><b>½× to 2⁴⁰×:</b> down to a miniature copy of the whole set</td>
    <td><b>~900×:</b> an elephant in Elephant Valley</td>
    <td><b>~4 million×:</b> a Julia-set-like island on the antenna</td>
  </tr>
</table>

## Getting started

### Windows: prebuilt executable

1. Download [`mandelbrot-set.exe`](https://github.com/ThiccTheo/mandelbrot-set/raw/main/mandelbrot-set.exe) (64-bit), or clone the repository and use the copy in its root.
2. Double-click it. It needs no other files from this repository.

> [!NOTE]
> The executable is not code-signed, so Windows SmartScreen may warn that it is unrecognized: choose **More info → Run anyway**. If Windows reports that `VCRUNTIME140.dll` is missing, install the [Microsoft Visual C++ Redistributable (x64)](https://aka.ms/vs/17/release/vc_redist.x64.exe).

### Build from source

Requires [Rust](https://rustup.rs/) 1.76 or later.

```sh
git clone https://github.com/ThiccTheo/mandelbrot-set.git
cd mandelbrot-set
cargo run --release
```

The first build compiles Bevy and takes a few minutes. Always build with `--release`: a debug build renders far more slowly.

Platform requirements:

- **Windows:** the MSVC C++ build tools, which the Rust installer offers to set up.
- **macOS:** the Xcode Command Line Tools (`xcode-select --install`).
- **Linux:** a few system packages for Bevy. On Debian or Ubuntu:

  ```sh
  sudo apt-get install g++ pkg-config libx11-dev libasound2-dev libudev-dev libxkbcommon-x11-0
  ```

  For Wayland, other distributions and GPU drivers, see Bevy's [Linux dependencies guide](https://github.com/bevyengine/bevy/blob/v0.13.2/docs/linux_dependencies.md).

## Controls

| Input | Action |
|---|---|
| Left click | Center the view on that point |
| <kbd>←</kbd> <kbd>↑</kbd> <kbd>→</kbd> <kbd>↓</kbd> or numpad <kbd>4</kbd> <kbd>8</kbd> <kbd>6</kbd> <kbd>2</kbd> | Pan by 100 pixels (the same on-screen distance at any zoom) |
| <kbd>+</kbd> (the <kbd>=</kbd> key, no Shift needed) or numpad <kbd>+</kbd> | Zoom in 2× |
| <kbd>-</kbd> or numpad <kbd>-</kbd> | Zoom out 2× |
| <kbd>R</kbd> | Reset to the starting view |

The explorer opens on the whole set. To find detail, click near the edge of the black region, zoom in, and repeat.

> [!TIP]
> Keys are matched by their position on a US keyboard layout. On other layouts, zoom uses the two keys to the left of <kbd>Backspace</kbd>.

## How it works

```mermaid
flowchart LR
    P["Pixel"] --> C["Complex number c<br/>(f64)"]
    C --> I["Iterate z ↦ z² + c<br/>from z = 0"]
    I -->|"escapes past radius 256"| S["Smooth escape count"]
    I -->|"reaches the iteration cap"| K["Black<br/>(treated as in the set)"]
    S --> G["Palette color"]
    G --> O["512 × 512 image"]
    K --> O
```

### Iteration

Each pixel is mapped to a complex number c = a + ib by scaling its offset from the center of the window and adding the center of the view. The vertical axis is flipped, because screen rows count downward. Starting from z = 0, the explorer repeatedly applies z ↦ z² + c, where z² = (x² − y²) + i2xy for z = x + iy, until z escapes or the iteration cap is reached. Points still bounded when the cap is reached are treated as in the set and drawn black.

All 262,144 pixels are computed in parallel with rayon. The image is recomputed only when the view changes, so the app is idle between inputs.

### Coloring

Escaped points are colored by how many iterations they took, cycling red → orange → yellow → green → blue → purple and back to red every 64 iterations. Because the cycle length is fixed, colors look the same at any depth.

Whole iteration counts would color the image in hard-edged bands, so the count is made fractional from how far z overshot the escape radius:

```text
smooth_n = n + 2 − log₂(|z|²) / 16
```

Here n is the number of iterations z survived before escaping, and 16 = log₂(256²) is the log of the squared escape radius. Any point past radius 2 is already certain to escape, but this estimate is only accurate well beyond that, so the loop continues to radius 256. That costs about 3 extra iterations per escaping pixel.

### Zoom and iteration cap

Each zoom level halves the width of the region shown, doubling the magnification. Near the boundary, points take longer to escape the closer you look (in places like Seahorse Valley, about 1.5 to 2× longer every 10 levels in tests), so the iteration cap doubles every 10 levels:

| Zoom level | 0 | 10 | 20 | 30 | 40 (max) |
|---|---|---|---|---|---|
| Magnification | 1× | 1,024× | ~1 million× | ~1 billion× | ~1.1 trillion× |
| Iteration cap | 200 | 400 | 800 | 1,600 | 3,200 |

Magnification is relative to the starting view. You can also zoom out 3 levels, to ⅛×.

### Why f64

An f32 keeps about 7 significant digits. Near the starting center, c = −0.75, neighboring pixels round to the same value at around level 17 (about 130,000×), and the image breaks into blocks. An f64 keeps about 16 digits, which in theory lasts until about level 46. Zoom stops at level 40 to stay well clear of that limit.

## Known limitations

- **CPU only.** Rendering is fast at 512 × 512 on a multi-core machine but would not scale to larger images.
- **Fixed 512 × 512 image.** On scaled displays (for example 150%), the image is upscaled to fill the window, so it looks slightly soft.
- **The iteration cap depends only on depth, not location.** Right next to miniature copies of the set, points escape so slowly that some are drawn black although they lie outside it. In one view tested at level 24, about a third of the black pixels would escape with more iterations.
- **One sample per pixel.** Very busy boundaries look speckled, since there is no anti-aliasing.
- **Zoom range.** Zoom is limited to between 2⁻³× and 2⁴⁰× (see [Why f64](#why-f64)).
- **Prebuilt binary for Windows only.** Other platforms build from source.

## Project structure

```
mandelbrot-set/
├── src/main.rs           # The entire app: view state, input, rendering and coloring
├── images/               # Screenshots and demo GIF used in this README
├── mandelbrot-set.exe    # Prebuilt Windows x64 release build
├── Cargo.toml            # Package manifest (Bevy 0.13, rayon)
├── Cargo.lock            # Locked dependency versions
├── CHANGELOG.md          # Changes since the original 2024 version
└── LICENSE               # MIT
```

## Credits

Written by Theo Lee: the original 2024 version, made without AI coding tools, and later the f64 upgrade, zoom keys, reset, click to center, iteration scaling, cycling palette and smooth coloring. [Claude](https://claude.ai) was also used to fix the bugs listed in the [changelog](CHANGELOG.md), tidy names, build the prebuilt executable, capture the screenshots and write the documentation.

Built with:

- [Bevy](https://bevyengine.org/) 0.13, by the Bevy contributors (MIT or Apache-2.0)
- [rayon](https://github.com/rayon-rs/rayon), by the rayon contributors (MIT or Apache-2.0)

## License

Released under the [MIT License](LICENSE).
