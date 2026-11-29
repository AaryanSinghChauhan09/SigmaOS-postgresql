# SigmaOS-postgresql

PostgreSQL connection config manager and DSN builder in Rust for SigmaOS.

## Testing

```bash
cargo test
```

## License

GPL-3.0-or-later


## Commands

```sh
usage: sigmaos-postgresql <command> [args]
commands:
  set host <h> port <p> db <d> user <u>   configure connection
  ssl <disable|prefer|require|verify-full> set SSL mode
  timeout <secs>                      set connect timeout
  show                                 show current config
  dsn                                  print libpq DSN (password from PGPASSWORD)
  jdbc                                 print JDBC URL
  status                               config path + summary
```

Run `sigmaos-postgresql --help` (or with no arguments) for usage.

## See Also

Related SigmaOS **data-science** repositories:

- [SigmaOS-airbyte](../SigmaOS-airbyte/README.md) — Airbyte ELT connector management for SigmaOS
- [SigmaOS-bigquery](../SigmaOS-bigquery/README.md) — BigQuery serverless data warehouse client for SigmaOS
- [SigmaOS-databricks](../SigmaOS-databricks/README.md) — Databricks lakehouse workspace and job integration for SigmaOS
- [SigmaOS-dbeaver](../SigmaOS-dbeaver/README.md) — DBeaver connection config reader and writer in Rust
- [SigmaOS-fivetran](../SigmaOS-fivetran/README.md) — Fivetran automated data pipeline connector for SigmaOS
