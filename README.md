# 🐱 nyancat

Rust terminal port of the classic Nyan Cat animation, with optional MP3 playback when built with the `audio` feature.

## Overview

- Binary name: `nyancat`
- Crate metadata and project links are defined in `Cargo.toml`.
- Command-line interface is implemented with `clap` in `src/cli.rs`.

## Build and run

### Default build (no audio feature)

```bash
cargo run --release
```

### With MP3 audio support (`audio-mp3` feature)

```bash
cargo run --release --features audio-mp3 -- --audio assets/audio.mp3
```

The feature alias `audio` also enables `audio-mp3`:

```bash
cargo run --release --features audio -- --audio assets/audio.mp3
```

### Get full CLI help

```bash
cargo run --release -- --help
```

## Common options

- `-n, --no-counter`: hide elapsed-time line
- `-s, --no-title`: do not set terminal title
- `-e, --no-clear`: keep previous frame contents
- `-d, --delay <ms>`: frame delay in milliseconds (default `90`)
- `-f, --frames <count>`: stop after a fixed frame count (`0` = infinite)
- `-W, --width <cols>` / `-H, --height <rows>`: auto-crop target size
- `-r/-R` and `-c/-C`: manual crop boundaries
- `-i, --intro`: compatibility intro flag
- `-a, --audio <mp3>` and `-m, --mute`: available only when compiled with `audio-mp3`

Runtime keys:

- `q` or `Esc`: quit
- `m`: toggle mute (only when built with `audio-mp3`)

## Inspiration and original sources

This project is inspired by prior terminal implementations:

- C implementation by K. Lange: <https://github.com/klange/nyancat>
- Ruby implementation by Ben Arblaster: <https://github.com/andatche/ruby_nyancat>

Original-source references cited by those projects:

- Original Nyan Cat animation source (prguitarman): <http://www.prguitarman.com/index.php?id=348>
- Original viral video reference: <http://www.youtube.com/watch?v=QH2-TGUlwu4>
- Original song reference: <http://momolabo.lolipop.jp/nyancatsong/Nyan/>

## Copyright and licensing boundaries

### Components and rights holders

- **This repository's Rust code**: licensed as `EUPL-1.2` (as declared in `Cargo.toml` package metadata).
- **Nyan Cat character/animation and related branding**: separate third-party intellectual property.
- **Associated audio/music and original video materials**: separate third-party intellectual property.

### License status summary

- Upstream implementations may distribute their own code under licenses such as `NCSA`.
- This repository's source code is licensed under `EUPL-1.2`.
- Code licenses (including `NCSA` and `EUPL-1.2`) apply to code, not to Nyan Cat media rights.

### Usage implications

- You may use, modify, and redistribute this repository's code under `EUPL-1.2` terms.
- You do **not** automatically receive rights to copy, redistribute, rehost, or commercially exploit Nyan Cat visual/audio assets.
- If your use involves original Nyan Cat media (animation frames, music, recordings, artwork, trademarks), obtain permission from the relevant rightsholders.

This section is informational and not legal advice.
