# jokowify

revolutionary new technology that turns any image into Jokowi.

![example](example.gif)

A fork of [obamify](https://github.com/Spu7Nix/obamify) by [Spu7Nix](https://github.com/Spu7Nix) — same engine, different face.
All credit for the algorithm, rendering and UI goes to the original project.

# How to use

**Use the ui at the top of the window to control the animation, choose between saved transformations, and generate new ones.** You can change the source image and target image, and choose how they are cropped to a square (tip: if both the images are faces, try making the eyes overlap). You can also change these advanced settings:

| Setting | Description |
| --- | --- |
| resolution | How many cells the images will be divided into. Higher resolution will capture more high frequency details. |
| proximity importance | How much the algorithm changes the original image to make it look like the target image. Increase this if you want a more subtle transformation. |
| algorithm | The algorithm used to calculate the assignment of each pixel. Optimal will find the mathematically optimal solution, but is extremely slow for high resolutions. |

# Building from source

1. Install [Rust](https://www.rust-lang.org/tools/install)
2. Run `cargo run --release` in the project folder

### Running the web version locally

1. Install [Rust](https://www.rust-lang.org/tools/install)
2. Install the required target with `rustup target add wasm32-unknown-unknown`
3. Install Trunk with `cargo install --locked trunk`
4. Run `trunk serve --release --open`

### Swapping in another face

1. Replace `src/app/calculate/target256.png` with a 256×256 square crop of the new face.
2. Replace `src/app/calculate/weights256.png` (per-cell importance map; all white = uniform).
3. Regenerate the bundled presets: `cargo run --release --bin gen_presets --features gen`.

`gen_presets` recomputes `presets/*/assignments.json` against the new target and rewrites the
`presets/*/target.png` and `presets/*/output.png` previews.

# Deploying the web build

```bash
trunk build --release --public-url ./
```

The `dist/` folder is fully relative-path based, so the same artifact works on
Cloudflare Workers/Pages, any static host, or an Arweave/ar.io manifest.

Workers (assets-only, temporary dev):

```bash
wrangler deploy      # uses wrangler.jsonc -> jokowify-dev.<account>.workers.dev
```

# Mobile & drawing

The toolbar switches to a touch layout below 620 px: the main action gets its own row,
buttons grow to ~42 px, and the canvas takes the remaining height. Nothing extra is shipped —
the responsive rules compile into the same wasm.

Drawing mode (the pencil) now runs in browsers too. The native build still refines the drawing
on a background thread; browsers have no threads, so the web build paints directly into the
cell colours as you drag. A pointer release ends the stroke.

# How it works

magic

# License

MIT — see [LICENSE](LICENSE). Original work © Spu7Nix.
