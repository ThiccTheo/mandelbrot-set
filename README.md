# mandelbrot-set

**A real-time Mandelbrot set explorer in Rust that zooms 2⁴⁰× (about a trillion) before running out of precision.**

![Four frames from one zoom: the whole set, then spirals at 2^16, 2^32 and 2^40 times magnification, ending on a tiny copy of the set](images/hero.png)

Arrow keys pan, plus and minus zoom, and every pixel is recomputed on the CPU in f64 across all cores. Bevy shows the result as a 512 × 512 image.

<table>
  <tr>
    <td><img src="images/demo.gif" height="240" alt="Zooming from the whole set down 40 levels into the bottom of Seahorse Valley"></td>
    <td><img src="images/spiral.png" height="240" alt="Yellow and orange double spiral at 2^32 times magnification"></td>
    <td><img src="images/deep.png" height="240" alt="A tiny black copy of the set inside green and blue rings, with eight spiral arms, at 2^40 times magnification"></td>
  </tr>
  <tr>
    <td>40 zoom levels, start to finish</td>
    <td>2³² ×: spirals in Seahorse Valley</td>
    <td>2⁴⁰ ×: a tiny copy of the whole set</td>
  </tr>
</table>

## How it works

**pixel → complex number c (f64) → iterate z ← z² + c until |z| > 2 → escape count → color → 512 × 512 image**

Each pixel maps to a point on the complex plane: `c = center + (pixel − middle) × scale`, with y flipped because screen y points down. Starting from z = 0, it repeats z ← z² + c, written out as (x² − y², 2xy) + c, until z escapes past radius 2 or it hits the iteration cap. Points that never escape are in the set and drawn black. The rest are colored by how fast they escaped, blending red → orange → yellow → green → blue → purple. All 262,144 pixels are computed in parallel with rayon, and only when the view actually changes.

Each zoom step halves the scale, and the iteration cap grows with depth, because points near the boundary take longer to escape the closer you look:

| Zoom level | 0 | 10 | 20 | 30 | 40 |
|---|---|---|---|---|---|
| Magnification | 1× | 1,024× | ~1 million× | ~1 billion× | ~1.1 trillion× |
| Iteration cap | 50 | 250 | 450 | 650 | 850 |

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
| ← ↑ → ↓ | Pan (a step is 100 pixels at any zoom) |
| + or numpad + | Zoom in 2× |
| − or numpad − | Zoom out 2× |
| R | Reset to the starting view |

It starts centered on the whole set. To find detail, pan toward the edge of the black, then zoom in.

## Known limits

- CPU only. Fast enough at 512 × 512 on a multi-core machine, but it doesn't scale to big windows.
- The window is a fixed 512 × 512. On scaled displays (say 150%), Windows stretches it, so it looks a little soft.
- The iteration cap grows linearly with zoom. That's enough for most of the set, but some regions need far more: deep in the middle of Seahorse Valley, the image goes black from about level 20 on.
- Colors are spread across the whole iteration cap, so deep zooms drift toward reds and yellows.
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
- **Zoom with + and −,** reset with R, and the iteration cap scales with zoom.
- **Starts centered on the set,** a little more zoomed in.

Bug fixes:

- It recomputed every pixel every frame even when nothing moved (about 3.9 cores busy at idle). It now redraws only when the view changes (about 0.4 cores, Bevy's own loop).
- Zoom had no limits and could go past f64's precision into blocky noise.
- The window could be resized, which only added grey borders around the fixed image.
- Double-clicking the exe also opened an empty console window.

## Credits

Written by Theo Lee: the original in 2024, before AI coding tools, and the f64 upgrade, zoom keys, reset and iteration scaling later on. I then used Claude to fix the bugs above, tidy names, take the screenshots, and write these docs.

- [Bevy](https://bevyengine.org/) 0.13 by the Bevy contributors, MIT or Apache-2.0.
- [rayon](https://github.com/rayon-rs/rayon) by the rayon contributors, MIT or Apache-2.0.

## License

MIT, see [LICENSE](LICENSE). Bevy and rayon keep their own licenses.
