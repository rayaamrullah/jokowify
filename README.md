# jokowify

turns any image into Jokowi. yes, really.

a tribute for our president for his dedication to the nation

![example](example.gif)

Try it at [jokowify.zone.id](https://jokowify.zone.id). 

hosted on ar.io, powered by Arweave, for the eternal legacy: [console.ar.io/ok86zOkflCS-WlwUtAyCFqKZZ8WgIYq3ST2ZzBO4YAY](https://console.ar.io/ok86zOkflCS-WlwUtAyCFqKZZ8WgIYq3ST2ZzBO4YAY).

This is a fork of [obamify](https://github.com/Spu7Nix/obamify) by Spu7Nix. Same engine, different face. The algorithm, the renderer and most of the UI are his work, not mine.

## How to use

The toolbar at the top (and bottom in phone) drives everything. Pick one of the saved transformations, or press "jokowify new image" and drop in your own photo. Both the source and the target can be cropped to a square, and here is the tip that actually matters: if both images are faces, line the eyes up.

"reverse" plays it the other way, Jokowi back into your photo. "save gif" records whichever direction is on.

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
2. Get [trunk](https://trunkrs.dev). The project pins Rust 1.85 and current trunk needs a newer compiler to build, so grab a binary from its [releases](https://github.com/trunk-rs/trunk/releases) or run `cargo +stable install --locked trunk`.
3. `trunk serve --release --open`

Tests: `cargo test --release`. They run both algorithms end to end and check that the morph actually lands on the target.

## Use another face

1. Drop a 256×256 square crop into `src/app/calculate/target256.png`
2. Replace `src/app/calculate/weights256.png` with a matching weight map. All white means every cell counts the same.
3. Run `cargo run --release --bin gen_presets --features gen`

That last command recomputes the assignments in `presets/` for the new target. The `output.png` previews in each preset folder are not regenerated.

## Deploy

Everything in `dist/` uses relative paths, so the folder works on any static host and as an Arweave manifest.

There are two places it goes.

**Dev, on Cloudflare Workers.** For trying things before they become permanent.

```bash
trunk build --release --public-url ./
wrangler deploy
```

**For real, on Arweave.** Uploads there can't be changed or deleted, so test on dev first, on a phone too.

```bash
./scripts/package.sh
npx @ardrive/turbo-sdk upload-folder --folder-path release --index-file index.html --wallet-file <wallet.json>
```

`package.sh` builds into `release/` and checks it: index.html present, no hidden or empty files, every file the page loads accounted for. Upload `release/`, never `dist/`. trunk rewrites `dist/` whenever it runs, and a half-finished build there has no index.html. The upload prints a manifest id. Point the ArNS name `jokowify` at it and the app shows up at `jokowify.ar.io`. Shipping a new version is the same two steps plus moving the name. Old uploads stay reachable by their own id.

**The domain.** ar.io gateways only answer for their own hostnames, so `jokowify.zone.id` goes through a small Worker in `domain/` that forwards every request to `jokowify.ar.io`, falling back to other gateways. It keeps no copy of the site. To set it up:

1. Add `jokowify.zone.id` as a site in Cloudflare (free plan is fine, zone.id is on the public suffix list).
2. In the zone.id panel, set the two NS records Cloudflare gives you.
3. Once Cloudflare says the zone is active, run `wrangler deploy` inside `domain/`. It attaches the domain and makes the DNS record itself.

Right now the domain is pinned to one upload with `MANIFEST_ID` in `domain/wrangler.jsonc`. Clear it to follow the ArNS name instead (i'm broke, can't afford ArNS).

### Releases

Every upload below is permanent. Any Arweave gateway can serve one by its id, `https://<gateway>/<manifest id>/`.

| date | manifest id | notes |
|---|---|---|
| 2026-11-30 | [`ok86zOkflCS-WlwUtAyCFqKZZ8WgIYq3ST2ZzBO4YAY`](https://console.ar.io/ok86zOkflCS-WlwUtAyCFqKZZ8WgIYq3ST2ZzBO4YAY) | first release, commit 0e7f0ba. what jokowify.zone.id serves. |
| 2026-11-30 | `TJ3esZQAenuipDAcyhjGt7HuiBlTQFd95e4yqe0pw2Q` | broken, don't use. uploaded from a half-built `dist/`, no index.html. |

## Drawing

The pencil opens drawing mode. On desktop a background thread keeps rearranging what you draw. Browsers have no threads, so the web build does the same work a slice at a time, then stops after a moment.

Six colours, the last one white, which is how you erase: it paints over whatever is there. Keys 1 to 6 pick a colour on a keyboard. "undo" throws away your last stroke, "clear" starts over.

Opening the page with `?draw` at the end of the URL jumps straight into drawing mode.

## How it works

black magic

## Support

jokowify already lives on Arweave. What it still needs is a permanent name: **jokowify.ar.io**. Bought outright it never expires, and that costs **$24.84** (about 26,608 ARIO) as of 30 November 2026. ArNS prices follow demand and the ARIO price, so the number on the day of purchase may be a little different.

If you want to chip in, the donation page has QR codes for every address: _link coming once it is on Arweave_. Or send directly:

| network | address |
|---|---|
| Solana | `EnvdAZiMxkzew1cpBg5xqzkcMajRELXCFm1o4TspUvTT` |
| Ethereum, BNB Chain, Base, Polygon | `0x81c5f91830bf34f31fb6bac3ecf2984bd28f3332` |
| Bitcoin (Taproot) | `bc1p7l8d3eyuzknxgphc3gff0d32q44urkxyjw9kesjx68xdt42t6nkqfqnxkm` |
| Bitcoin (Native SegWit) | `bc1qv5n0u8g3qu2a26rz5xtvtjr6tgw3dw3hlx8sjv` |

Send on the network you picked. Coins sent on the wrong one can be gone for good.

## License

MIT. See [LICENSE](LICENSE). Original work by Spu7Nix.
