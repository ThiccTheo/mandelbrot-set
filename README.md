# mandelbrot-set

**A real-time Mandelbrot set explorer in Rust that zooms 2⁴⁰× (about a trillion) before running out of precision.**

![Four views: the whole set, rainbow seahorse-shaped spirals at 2^40 times magnification, a many-armed snowflake star at 2^33, and giant double spirals at 2^18](images/hero.png)

Click to center, plus and minus to zoom, arrow keys to nudge. Every pixel is recomputed on the CPU in f64 across all cores, and Bevy shows the result as a 512 × 512 image.

<table>
  <tr>
    <td><img src="images/demo.gif" height="240" alt="Zooming straight in from the whole set, through a five-armed star, snowflake branches and rainbow rings, to a tiny copy of the set"></td>
    <td><img src="images/elephant.png" height="240" alt="A whole elephant: a spiral body on the left and a long trunk curling up on the right, at about 900 times magnification"></td>
    <td><img src="images/julia.png" height="240" alt="A diamond-shaped island of linked spirals glowing red on purple, at about 4 million times magnification"></td>
  </tr>
  <tr>
    <td>Straight down to a tiny copy of the whole set</td>
    <td>900×: one of the elephants in Elephant Valley</td>
    <td>4 million×: a Julia set shape hiding on the spike</td>
  </tr>
</table>

## How it works

**pixel → complex number c (f64) → iterate z ← z² + c until z escapes → smooth escape count → color → 512 × 512 image**

Each pixel maps to a point on the complex plane: `c = center + (pixel − middle) × scale`, with y flipped because screen y points down. Starting from z = 0, it repeats z ← z² + c, written out as (x² − y², 2xy) + c, until z escapes or it hits the iteration cap. Points that never escape are in the set and drawn black. The rest are colored by how many steps they took to escape, cycling red → orange → yellow → green → blue → purple and back every 64 steps, so the colors look the same at any depth.

Whole step counts would color the image in hard-edged rings, so the count is made fractional: `n + 2 − log₂(|z|²) / 16`, based on how far z overshot the escape radius. Anything past radius 2 is already sure to escape, but the loop runs on to radius 256, where that estimate is accurate. It costs about 3 extra steps per pixel.

All 262,144 pixels are computed in parallel with rayon, and only when the view actually changes.

Each zoom step halves the scale. The iteration cap doubles every 10 zoom levels (up to 5,000), because points near the boundary take longer to escape the closer you look, and in places like Seahorse Valley that time grows about 1.5 to 2× every 10 levels:

| Zoom level | 0 | 10 | 20 | 30 | 40 |
|---|---|---|---|---|---|
| Magnification | 1× | 1,024× | ~1 million× | ~1 billion× | ~1.1 trillion× |
| Iteration cap | 200 | 400 | 800 | 1,600 | 3,200 |

Why f64: f32 keeps about 7 significant digits, so near |c| ≈ 0.75 neighboring pixels become the same number around level 17 (about 100,000×) and the image breaks into blocks. f64 keeps about 16 digits, which on paper lasts to about level 46. Zoom stops at 40 to stay clear of that edge.

## Run it

**Windows (64-bit):** clone or download the repo, then double-click `mandelbrot-set.exe` in the root folder. It needs nothing next to it.

> If Windows says `VCRUNTIME140.dll` is missing, install the [Microsoft Visual C++ Redistributable (x64)](https://aka.ms/vs/17/release/vc_redist.x64.exe). Windows may also warn that the exe is unrecognized, since it isn't signed; click **More info → Run anyway**.

**Build:** needs [Rust](https://rustup.rs/). From the repo folder:

```sh
cargo run --release
```

The first build compiles Bevy and takes a few minutes. Use `--release`: a debug build is far slower. On Linux, Bevy also needs the ALSA and udev development packages (`libasound2-dev libudev-dev` on Debian/Ubuntu).

## Using it

| Key | Does |
|---|---|
| Click | Center on that point |
| ← ↑ → ↓ or numpad 8 2 4 6 | Pan (a step is 100 pixels at any zoom) |
| + or numpad + | Zoom in 2× |
| − or numpad − | Zoom out 2× |
| R | Reset to the starting view |

It starts centered on the whole set. To find detail, click near the edge of the black, then zoom in, and repeat.

## Known limits

- CPU only. Fast enough at 512 × 512 on a multi-core machine, but it doesn't scale to big windows.
- The window is a fixed 512 × 512. On scaled displays (say 150%), Windows stretches it, so it looks a little soft.
- The iteration cap depends only on zoom depth, not on where you are. Right next to tiny copies of the set, points escape so slowly that some still show as black: in one spot I checked at level 24, about a third of the black would escape with more iterations.
- Each pixel is one sample, so very busy boundaries look speckled.
- Zoom stops at 2⁴⁰ (f64 limit, see above) and 2⁻³.
- The prebuilt exe is Windows only; other platforms build from source.

## Repo

```
src/main.rs          the whole app: view, input, rendering, coloring
images/              README pictures
mandelbrot-set.exe   prebuilt Windows release build
Cargo.toml           Bevy 0.13 and rayon
LICENSE              MIT
```

### Changes since the original

The 2024 version worked in f32 and zoomed with the scroll wheel. Since then:

- **f64 everywhere:** the view lives in its own f64 resource instead of Bevy's f32 camera, which was the real precision ceiling.
- **Click to center,** zoom with + and −, reset with R, and numpad arrows work too.
- **The iteration cap doubles every 10 zoom levels,** so deep zooms no longer turn solid black.
- **The palette cycles every 64 steps** instead of stretching over the cap, so colors stay vivid at any depth.
- **Smooth coloring** blends between steps, so there are no more rings.
- **Starts centered on the set,** a little more zoomed in.

Bug fixes:

- It recomputed every pixel every frame even when nothing moved (about 3.9 cores busy at idle). It now redraws only when the view changes (about 0.4 cores, Bevy's own loop).
- Zoom had no limits and could go past f64's precision into blocky noise.
- The window could be resized, which only added grey borders around the fixed image.
- Double-clicking the exe also opened an empty console window.

## Credits

Written by Theo Lee: the original in 2024, before AI coding tools, and the f64 upgrade, zoom keys, reset, click to center, iteration scaling, cycling palette and smooth coloring later on. I then used Claude to fix the bugs above, tidy names, take the screenshots, and write these docs.

- [Bevy](https://bevyengine.org/) 0.13 by the Bevy contributors, MIT or Apache-2.0.
- [rayon](https://github.com/rayon-rs/rayon) by the rayon contributors, MIT or Apache-2.0.

## License

MIT, see [LICENSE](LICENSE). Bevy and rayon keep their own licenses.
