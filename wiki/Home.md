# SigmaOS-postgresql

SigmaOS-postgresql stores connection settings and creates password-free
connection URIs. It does not connect to a database.

## Pages

- [Component guide](postgresql_Wiki.md) — commands, security, persistence,
  interfaces, and development plan.
- [Repository README](../README.md)
- [Current status and agent rules](../STATUS.md)

## Contract

The component provides `postgresql_connection_config` and
`postgresql_dsn_builder`. No direct SigmaOS component dependencies are
declared.
