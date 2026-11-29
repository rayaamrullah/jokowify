# jokowify

turns any image into Jokowi. yes, really.

a tribute for our president for his dedication to the nation

![example](example.gif)

This is a fork of [obamify](https://github.com/Spu7Nix/obamify) by Spu7Nix. Same engine, different face. The algorithm, the renderer and most of the UI are his work, not mine.

## How to use

The toolbar at the top drives everything. Pick one of the saved transformations, or press "jokowify new image" and drop in your own photo. Both the source and the target can be cropped to a square, and here is the tip that actually matters: if both images are faces, line the eyes up.

Three extra knobs, if you want them:

| setting | what it does |
|---|---|
| resolution | how many cells the image gets cut into. More cells, more detail. |
| proximity importance | how far the algorithm may move things. Raise it if you want a gentler morph. |
| algorithm | "optimal" finds the best answer and takes forever. "fast" is the genetic search. |

## Build it yourself

1. Install [Rust](https://www.rust-lang.org/tools/install)
2. `cargo run --release`

Web version:

1. `rustup target add wasm32-unknown-unknown`
2. `cargo install --locked trunk`
3. `trunk serve --release --open`

## Use another face

1. Drop a 256×256 square crop into `src/app/calculate/target256.png`
2. Replace `src/app/calculate/weights256.png` with a matching weight map. All white means every cell counts the same.
3. Run `cargo run --release --bin gen_presets --features gen`

That last command recomputes the assignments in `presets/` for the new target. The `output.png` previews in each preset folder are not regenerated.

## Deploy

```bash
trunk build --release --public-url ./
```

Everything in `dist/` uses relative paths, so the same folder works on Cloudflare, any static host, or an Arweave manifest.

Quick dev deploy on Cloudflare Workers:

```bash
wrangler deploy
```

Ready for Arweave / ar.io:

```bash
./scripts/package.sh
```

That builds, zips `dist/` into `jokowify-web.zip`, and reminds you to upload it as a folder manifest. Point an ArNS name at the manifest id once it lands.

## Phones and drawing

Below 620 px the layout switches to touch. The main button sits under the title, and the preset picker, play, reverse and gif move to a bar at the bottom, within thumb reach. Every target is 44 px tall. None of that adds weight to the wasm.

The pencil opens drawing mode. On desktop a background thread keeps rearranging what you draw. Browsers have no threads, so the web build does the same work a slice at a time, then stops after a moment.

Six colours, the last one white, which is how you erase: it paints over whatever is there. Keys 1 to 6 pick a colour on a keyboard. "undo" throws away your last stroke, "clear" starts over.

Opening the page with `?draw` at the end of the URL jumps straight into drawing mode.

## How it works

magic

## License

MIT. See [LICENSE](LICENSE). Original work by Spu7Nix.
