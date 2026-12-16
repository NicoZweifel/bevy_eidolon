# 👾 bevy_eidolon

[![License](https://img.shields.io/badge/license-MIT%2FApache-blue.svg)](https://github.com/NicoZweifel/bevy_eidolon?tab=readme-ov-file#license)
[![Crates.io](https://img.shields.io/crates/v/bevy_eidolon.svg)](https://crates.io/crates/bevy_eidolon)
[![Downloads](https://img.shields.io/crates/d/bevy_eidolon.svg)](https://crates.io/crates/bevy_eidolon)
[![Docs](https://docs.rs/bevy_eidolon/badge.svg)](https://docs.rs/bevy_eidolon/)
[![CI](https://github.com/NicoZweifel/bevy_eidolon/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/NicoZweifel/bevy_eidolon/actions/workflows/ci.yml)

> _"Reality is illusion"_

This is a generic instanced material, mostly for grass, foliage assemblies but could be used for
fur or particles and as a high-performance replacement for gizmos when writing debugging tools in the future.

I am planning to use this as a base for other instanced materials, similar to the `Material` and `MaterialExtension` in Bevy.

> [!CAUTION]
> This package is in early development.

## What is this for?

Drawing a lot of instances (millions) that require GPU-driven rendering with no transparency/alpha masking and that need some variation in scale, color, etc.,
but can't be reasonably done with the default material pipeline.

Examples include grass, assemblies for foliage/trees and tools to debug them, as well as related systems (scattering, height mapping, obstacles).

## Scope & Philosophy

The standard implementation only supports simple colors and basic features.

> [!IMPORTANT]
> **I don't want this to become a monster material that supports everything.**

However, there is an example on how to use the standard PBR lighting, and I don't mind adding specific examples if the API is a bit more mature.

I want to focus on composability and declarativity to make it as simple as possible to write new features as custom materials.

## Contributing

Pull requests and commits follow [Conventional Commits](https://www.conventionalcommits.org/) (enforced in CI and used by [`release-plz`](https://release-plz.dev/) for automatic versioning and changelog generation).

### Development

Local CI and visual snapshot tasks are managed with [`cargo-make`](https://github.com/sagiegurari/cargo-make), [`cargo-nextest`](https://nexte.st/), and [`dprint`](https://dprint.dev/) (see [`Makefile.toml`](./Makefile.toml)):

```sh
cargo install cargo-make cargo-nextest dprint
```

| Command                       | Description                                                                                 |
| ----------------------------- | ------------------------------------------------------------------------------------------- |
| `cargo make ci`               | Run the local CI suite (`fmt-check`, `lint`, `docs`, `examples`, `test`)                    |
| `cargo make fmt`              | Format Rust, JSON, TOML, YAML, and Markdown files                                           |
| `cargo make fmt-check`        | Check formatting for all supported files                                                    |
| `cargo make lint`             | Run Clippy (`-D warnings`)                                                                  |
| `cargo make docs`             | Build crate documentation                                                                   |
| `cargo make examples`         | Check all examples                                                                          |
| `cargo make test`             | Run unit tests with `cargo-nextest`                                                         |
| `cargo make snapshots`        | Run headless GPU visual snapshot tests (`nv-flip`; diffs saved to `target/snapshot-diffs/`) |
| `cargo make snapshots-update` | Regenerate golden snapshot baselines in `tests/snapshots/`                                  |

## License

Dual-licensed:

- MIT License ([LICENSE-MIT](LICENSE-MIT) or [http://opensource.org/licenses/MIT](http://opensource.org/licenses/MIT))
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or [http://www.apache.org/licenses/LICENSE-2.0](http://www.apache.org/licenses/LICENSE-2.0))

## Compatibility

| bevy | bevy_eidolon |
| ---- | ------------ |
| 0.20 | 0.6+         |
| 0.19 | 0.5+         |
| 0.18 | 0.3+         |
| 0.17 | 0.1          |

## Notes

- Uses a custom pipeline for the `VisibilityRange` because of conflicting indices with the standard pipeline. Might also be replaced by something else in the future.
- This is work in progress, I am open to discussions about the API (cover some shapes, simple cases), for now it's just a proof of concept.
