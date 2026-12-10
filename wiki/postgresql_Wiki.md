# SigmaOS-postgresql

SigmaOS-postgresql manages local connection profiles and renders password-free
connection URIs for callers. It does not open database connections, install a
database, or store credentials.

## Component contract

- **Provides:** `postgresql_connection_config`, `postgresql_dsn_builder`
- **Dependencies:** none declared
- **Configuration:** `$XDG_CONFIG_HOME/sigmaos/postgresql.json`, falling back
  to `$HOME/.config/sigmaos/postgresql.json`
- **License:** GPL-3.0-or-later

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

`set` creates or replaces the profile. `ssl` accepts `disable`, `prefer`,
`require`, or `verify-full`. A timeout of zero means wait indefinitely when a
caller uses the configured connection options. `show` and `status` do not
display credentials.

The `dsn` output omits the password. A database client authenticates using the
calling process's `PGPASSWORD` environment variable when needed. The `jdbc`
output also omits username and password.

## Validation and persistence

Hosts must be valid IPv4/IPv6 literals or DNS names. URI usernames and database
names are percent-encoded, and IPv6 literals are bracketed in the authority.
Malformed or unreadable saved configuration is an error. The `set` command can
replace invalid saved state.

On Unix, the component directory is restricted to mode `0700` and the config
file to `0600`. Updates are written to a unique temporary file in the same
directory, synced, and atomically renamed into place. The directory is synced
after replacement. When no absolute XDG config path or home directory is
available, the command fails instead of writing under a shared temporary
directory. Existing permissions are tightened on load. Symlink configs and
unknown JSON fields are rejected, including unexpected credential fields.

## Build and verification

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

Tests cover valid and invalid profile values, URI escaping, IPv6, private file
permissions, atomic replacement, missing/corrupt config behavior, and CLI
recovery.

## Integration boundaries

- [SigmaOS component registry](https://github.com/AaryanSinghChauhan09/SigmaOS/blob/main/COMPONENTS.toml)
- [SigmaOS component contracts](https://github.com/AaryanSinghChauhan09/SigmaOS/blob/main/CONSOLIDATION.toml)
- [SigmaOS-postgresql source repository](https://github.com/AaryanSinghChauhan09/SigmaOS-postgresql)

Client connection code remains with the owning database client component; no
client dependency is declared here.

## Development plan

1. Keep persistence and URI behavior covered by deterministic tests.
2. Add a client adapter only after its caller and ownership contract are
   defined in the SigmaOS registry.
3. Keep implementation claims limited to configuration and URI building until
   live connection behavior has real integration coverage.
