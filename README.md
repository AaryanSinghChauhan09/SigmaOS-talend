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

## See Also

- [SigmaOS-dbeaver](https://github.com/AaryanSinghChauhan09/SigmaOS-dbeaver)
- [SigmaOS-airflow](https://github.com/AaryanSinghChauhan09/SigmaOS-airflow)
