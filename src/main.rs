//! sigmaos-postgresql — SigmaOS PostgreSQL connection config CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_postgresql::PostgresConfig`.
//! Config persists as JSON under `$XDG_CONFIG_HOME/sigmaos/postgresql.json`.
//! Passwords always come from `PGPASSWORD` — never stored.

use sigmaos_postgresql::{PostgresConfig, SslMode};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".config");
            p
        });
    base.join("sigmaos/postgresql.json")
}

fn load() -> Option<PostgresConfig> {
    fs::read_to_string(state_path())
        .ok()
        .and_then(|t| serde_json::from_str::<PostgresConfig>(&t).ok())
}

fn save(cfg: &PostgresConfig) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn require(cfg: &Option<PostgresConfig>) -> Result<&PostgresConfig, String> {
    cfg.as_ref().ok_or_else(|| "no connection configured — run 'sigmaos-postgresql set host <h> port <p> db <d> user <u>' first".to_string())
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-postgresql <command> [args]");
    eprintln!("commands:");
    eprintln!("  set host <h> port <p> db <d> user <u>   configure connection");
    eprintln!("  ssl <disable|prefer|require|verify-full> set SSL mode");
    eprintln!("  timeout <secs>                      set connect timeout");
    eprintln!("  show                                 show current config");
    eprintln!("  dsn                                  print libpq DSN (password from PGPASSWORD)");
    eprintln!("  jdbc                                 print JDBC URL");
    eprintln!("  status                               config path + summary");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut cfg = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "set" => {
                if args.len() != 9
                    || args[1] != "host"
                    || args[3] != "port"
                    || args[5] != "db"
                    || args[7] != "user"
                {
                    return Err(
                        "usage: sigmaos-postgresql set host <h> port <p> db <d> user <u>".into(),
                    );
                }
                let port: u16 = args[4].parse().map_err(|_| "invalid port".to_string())?;
                cfg = Some(
                    PostgresConfig::new(&args[2], port, &args[6], &args[8])
                        .map_err(|e| e.to_string())?,
                );
                save(cfg.as_ref().unwrap())?;
                println!("configured {}:{}/{} as {}", args[2], port, args[6], args[8]);
            }
            "ssl" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-postgresql ssl <mode>".into());
                }
                let c = cfg
                    .as_mut()
                    .ok_or_else(|| "no connection configured".to_string())?;
                c.ssl_mode = match args[1].as_str() {
                    "disable" => SslMode::Disable,
                    "prefer" => SslMode::Prefer,
                    "require" => SslMode::Require,
                    "verify-full" => SslMode::VerifyFull,
                    other => return Err(format!("invalid ssl mode '{other}'")),
                };
                save(c)?;
                println!("sslmode={}", args[1]);
            }
            "timeout" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-postgresql timeout <secs>".into());
                }
                let c = cfg
                    .as_mut()
                    .ok_or_else(|| "no connection configured".to_string())?;
                c.connect_timeout_secs = args[1].parse().map_err(|_| "invalid secs".to_string())?;
                save(c)?;
                println!("connect_timeout={}s", args[1]);
            }
            "show" => {
                let c = require(&cfg)?;
                println!("host: {}", c.host);
                println!("port: {}", c.port);
                println!("database: {}", c.database);
                println!("username: {}", c.username);
                println!("ssl_mode: {:?}", c.ssl_mode);
                println!("connect_timeout_secs: {}", c.connect_timeout_secs);
            }
            "dsn" => println!("{}", require(&cfg)?.to_dsn()),
            "jdbc" => println!("{}", require(&cfg)?.to_jdbc_url()),
            "status" => {
                match &cfg {
                    Some(c) => println!("configured: {}:{}/{}", c.host, c.port, c.database),
                    None => println!("configured: no"),
                }
                println!("config: {}", state_path().display());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-postgresql: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
