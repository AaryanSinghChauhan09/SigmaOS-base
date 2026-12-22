# SigmaOS-base

> SigmaOS-base CLI — front-end over the `SigmaOS_base` integration library

Base-system integration for SigmaOS: database inventory, component
launch/status, and version reporting across the fleet's base layer.

## Details

- **Kind:** binary + library (`SigmaOS-base` / `SigmaOS_base`)
- **Language:** Rust
- **Maturity:** implemented — see `COMPONENT.toml`
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-base <databases|launch|status|version>
sigmaos-base --help
```

## See Also

- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) —
  fleet registry this reports against
- [SigmaOS-system](https://github.com/AaryanSinghChauhan09/SigmaOS-system)
