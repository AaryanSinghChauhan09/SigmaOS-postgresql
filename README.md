# SigmaOS-postgresql

SigmaOS-postgresql stores PostgreSQL connection settings and renders
password-free connection URIs. It does not open database connections or store
credentials.

## Commands

```sh
sigmaos-postgresql set host db.example port 5432 db analytics user reader
sigmaos-postgresql ssl verify-full
sigmaos-postgresql timeout 10
sigmaos-postgresql show
sigmaos-postgresql dsn
sigmaos-postgresql jdbc
sigmaos-postgresql status
```

Configuration is stored as JSON at
`$XDG_CONFIG_HOME/sigmaos/postgresql.json`, or under `$HOME/.config` when
`XDG_CONFIG_HOME` is unset. The selected base path must be absolute. The
application directory is mode `0700`, and the config file is mode `0600` on
Unix; existing config permissions are tightened when loaded. Symlink config
files and unknown config fields are rejected. Updates use a temporary file,
sync, and atomic rename. Invalid or unreadable config is reported instead of
being treated as an empty profile.

The `dsn` command prints a password-free URI. Set `PGPASSWORD` in the calling
environment when a client needs a password; the value is never persisted or
printed by this component. The `jdbc` command emits a URL without user or
password information.

## Development checks

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

Tests cover URI escaping, IPv4/IPv6 and DNS hosts, invalid config data, atomic
replacement, private file permissions, config path selection, and CLI state
handling.

## Component contract

- **Provides:** `postgresql_connection_config`, `postgresql_dsn_builder`
- **Dependencies:** none declared
- **License:** GPL-3.0-or-later

## What's next

- Declared next milestone: Integrate configuration with a SigmaOS-owned database client
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS component registry](https://github.com/AaryanSinghChauhan09/SigmaOS/blob/main/COMPONENTS.toml)
- [SigmaOS component consolidation map](https://github.com/AaryanSinghChauhan09/SigmaOS/blob/main/CONSOLIDATION.toml)
- [SigmaOS-postgresql Wiki](https://github.com/AaryanSinghChauhan09/SigmaOS-postgresql/wiki)
