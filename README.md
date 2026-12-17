# sniglet-rs

[![GitHub](https://img.shields.io/badge/github-smearor%2Fsniglet--rs-blue)](https://github.com/smearor/sniglet-rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Fonts: OFL-1.1](https://img.shields.io/badge/fonts-OFL--1.1-orange)](crates/sniglet/assets/FONT-LICENSE.txt)

The [Sniglet](https://www.theleagueofmoveabletype.com/sniglet) typeface by Haley Fiege ([The League of Moveable Type](https://www.theleagueofmoveabletype.com/)) as Rust embedded-font constants - a rounded, bubbly display face with a playful-retro character.

## Usage

```toml
[dependencies]
sniglet = { git = "https://github.com/smearor/sniglet-rs", features = ["all"] }
```

```rust
// install into fontconfig's per-app font dir
sniglet::SNIGLET.install_app("my-app");

// or into a directory of your choice
sniglet::SNIGLET_REGULAR.install(dir);
```

`SNIGLET_REGULAR` is an [`EmbeddedFont`](https://github.com/smearor/smearor-commons) constant behind the `regular` feature flag; `SNIGLET` is the [`EmbeddedFonts`] set (feature `all`).

| Feature | Constant | File |
|---|---|---|
| `regular` | `SNIGLET_REGULAR` | `Sniglet-Regular.otf` |

## Font License

The font file in `crates/sniglet/assets/` is licensed under the [SIL Open Font License 1.1](crates/sniglet/assets/FONT-LICENSE.txt) (c) 2008 Haley Fiege, Reserved Font Name "Sniglet".

## Crate License

The crate source is licensed under [MIT](LICENSE).
