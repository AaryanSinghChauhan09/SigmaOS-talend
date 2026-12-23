# SigmaOS-talend

> SigmaOS-talend CLI — front-end over the `SigmaOS_talend` integration library

Data-integration component for SigmaOS: job management, launch/status
helpers, and pipeline metadata for Talend-class ETL workloads.

## Details

- **Kind:** binary + library (`SigmaOS-talend` / `SigmaOS_talend`)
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
sigmaos-talend <launch|status|jobs>
sigmaos-talend --help
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-dbeaver](https://github.com/AaryanSinghChauhan09/SigmaOS-dbeaver)
- [SigmaOS-airflow](https://github.com/AaryanSinghChauhan09/SigmaOS-airflow)
