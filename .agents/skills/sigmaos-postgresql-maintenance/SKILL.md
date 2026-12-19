---
name: sigmaos-postgresql-maintenance
description: " Maintain SigmaOS-postgresql connection validation, password-free URI output, private config persistence, and CLI tests."
---

# SigmaOS-postgresql Maintenance

Use this skill when changing connection settings, URI generation, config
storage, CLI behavior, tests, or related documentation.

## Source of truth

- `COMPONENT.toml` defines the component contract and maturity.
- `src/lib.rs` owns connection validation, URI rendering, and typed errors.
- `src/main.rs` owns config path selection, JSON persistence, and commands.
- `tests/cli.rs` covers observable CLI behavior with isolated config paths.
- `README.md`, `STATUS.md`, and `wiki/postgresql_Wiki.md` describe supported
  behavior and limitations.

## Change guidance

- Never put passwords in the persisted config or generated URI. Rely on the
  caller's `PGPASSWORD` environment when an external client authenticates.
- Validate hosts as IP addresses or DNS names and percent-encode URI fields.
  Bracket IPv6 literals in URI authorities.
- Keep config updates atomic: create a unique temporary file in the target
  directory, write and sync it, rename it into place, then sync the directory
  where supported.
- On Unix, keep the app config directory mode `0700` and config file mode
  `0600`, and tighten existing files on load. Reject symlink config files and
  unknown JSON fields so credential fields cannot be silently retained. Do
  not fall back to shared temporary directories when home config paths are
  unavailable.
- Distinguish missing config from unreadable or malformed config. Let the
  explicit `set` command recover by replacing invalid state.
- Keep component dependencies explicit. Do not declare a client dependency
  until this component actually calls that client.
- Tests use unique temporary paths and Arrange-Act-Assert; avoid process-global
  environment mutation inside parallel unit tests.

## Required checks

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

Do not claim runtime database connectivity: this component builds connection
configuration and URIs but does not connect to a database.
