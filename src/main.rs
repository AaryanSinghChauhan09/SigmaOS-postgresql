//! sigmaos-postgresql — SigmaOS PostgreSQL connection config CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_postgresql::PostgresConfig`.
//! Config persists as JSON under `$XDG_CONFIG_HOME/sigmaos/postgresql.json`.
//! Passwords always come from `PGPASSWORD` — never stored.

use sigmaos_postgresql::{PostgresConfig, SslMode};
use std::env;
#[cfg(unix)]
use std::fs::File;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::exit;
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn state_path() -> Result<PathBuf, String> {
    state_path_from(env::var_os("XDG_CONFIG_HOME"), env::var_os("HOME"))
}

fn state_path_from(
    xdg_config_home: Option<std::ffi::OsString>,
    home: Option<std::ffi::OsString>,
) -> Result<PathBuf, String> {
    let base = if let Some(xdg) = xdg_config_home {
        let path = PathBuf::from(xdg);
        if !path.is_absolute() {
            return Err("XDG_CONFIG_HOME must be an absolute path".into());
        }
        path
    } else if let Some(home) = home {
        let path = PathBuf::from(home);
        if !path.is_absolute() {
            return Err("HOME must be an absolute path".into());
        }
        path.join(".config")
    } else {
        return Err("set XDG_CONFIG_HOME or HOME to choose a config directory".into());
    };
    Ok(base.join("sigmaos/postgresql.json"))
}

fn load_from(path: &Path) -> Result<Option<PostgresConfig>, String> {
    match fs::symlink_metadata(path) {
        Ok(_) => secure_existing_config(path)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("cannot inspect {}: {error}", path.display())),
    }
    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let cfg: PostgresConfig = serde_json::from_str(&text)
        .map_err(|error| format!("invalid config {}: {error}", path.display()))?;
    cfg.validate()
        .map_err(|error| format!("invalid config {}: {error}", path.display()))?;
    Ok(Some(cfg))
}

#[cfg(unix)]
fn secure_existing_config(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let dir = path
        .parent()
        .ok_or_else(|| format!("config path has no parent: {}", path.display()))?;
    ensure_private_directory(dir)?;
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("cannot inspect config {}: {error}", path.display()))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!("config must be a regular file: {}", path.display()));
    }
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
        .map_err(|error| format!("cannot secure config {}: {error}", path.display()))
}

#[cfg(not(unix))]
fn secure_existing_config(path: &Path) -> Result<(), String> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("cannot inspect config {}: {error}", path.display()))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!("config must be a regular file: {}", path.display()));
    }
    Ok(())
}

struct TempFileGuard(PathBuf);

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn create_private_file(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

fn save_to(path: &Path, cfg: &PostgresConfig) -> Result<(), String> {
    cfg.validate()
        .map_err(|error| format!("refusing invalid config: {error}"))?;
    let text = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    let dir = path
        .parent()
        .ok_or_else(|| format!("config path has no parent: {}", path.display()))?;
    fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    ensure_private_directory(dir)?;

    let file_name = path
        .file_name()
        .ok_or_else(|| format!("config path has no file name: {}", path.display()))?
        .to_string_lossy();
    let mut temp_path = None;
    let mut temp_file = None;
    for _ in 0..32 {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let candidate = dir.join(format!(
            ".{file_name}.{}.{}.tmp",
            std::process::id(),
            sequence
        ));
        match create_private_file(&candidate) {
            Ok(file) => {
                temp_path = Some(candidate);
                temp_file = Some(file);
                break;
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(format!(
                    "cannot create temporary config in {}: {error}",
                    dir.display()
                ))
            }
        }
    }
    let temp_path =
        temp_path.ok_or_else(|| "could not allocate a unique temporary config".to_string())?;
    let _guard = TempFileGuard(temp_path.clone());
    let mut temp_file =
        temp_file.ok_or_else(|| "temporary config file was not created".to_string())?;
    temp_file
        .write_all(text.as_bytes())
        .and_then(|()| temp_file.sync_all())
        .map_err(|error| format!("cannot write temporary config: {error}"))?;
    drop(temp_file);
    fs::rename(&temp_path, path)
        .map_err(|error| format!("cannot replace {}: {error}", path.display()))?;
    #[cfg(unix)]
    File::open(dir)
        .and_then(|directory| directory.sync_all())
        .map_err(|error| format!("cannot sync config directory {}: {error}", dir.display()))?;
    Ok(())
}

#[cfg(unix)]
fn ensure_private_directory(dir: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let metadata = fs::symlink_metadata(dir)
        .map_err(|error| format!("cannot inspect config directory {}: {error}", dir.display()))?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(format!(
            "config directory must be a real directory: {}",
            dir.display()
        ));
    }
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
        .map_err(|error| format!("cannot secure config directory {}: {error}", dir.display()))
}

#[cfg(not(unix))]
fn ensure_private_directory(dir: &Path) -> Result<(), String> {
    if !fs::metadata(dir)
        .map_err(|error| format!("cannot inspect config directory {}: {error}", dir.display()))?
        .is_dir()
    {
        return Err(format!("config path is not a directory: {}", dir.display()));
    }
    Ok(())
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
    eprintln!(
        "  dsn                                  print password-free libpq URI (uses PGPASSWORD)"
    );
    eprintln!("  jdbc                                 print JDBC URL");
    eprintln!("  status                               config path + summary");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let config_path = match state_path() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("sigmaos-postgresql: {error}");
            exit(1);
        }
    };
    let mut cfg = if args[0] == "set" {
        None
    } else {
        match load_from(&config_path) {
            Ok(cfg) => cfg,
            Err(error) => {
                eprintln!("sigmaos-postgresql: {error}");
                exit(1);
            }
        }
    };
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
                let new_cfg = PostgresConfig::new(&args[2], port, &args[6], &args[8])
                    .map_err(|e| e.to_string())?;
                save_to(&config_path, &new_cfg)?;
                cfg = Some(new_cfg);
                println!("connection configuration saved");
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
                save_to(&config_path, c)?;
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
                save_to(&config_path, c)?;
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
                    Some(_) => println!("configured: yes"),
                    None => println!("configured: no"),
                }
                println!("config: {}", config_path.display());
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

#[cfg(test)]
mod tests {
    use super::*;
    static TEST_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    fn temporary_config_path() -> (PathBuf, PathBuf) {
        let root = env::temp_dir().join(format!(
            "sigmaos-postgresql-test-{}-{}",
            std::process::id(),
            TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        (root.clone(), root.join("sigmaos/postgresql.json"))
    }

    #[test]
    fn config_path_uses_absolute_xdg_home_first() {
        // Arrange
        let xdg = Some(std::ffi::OsString::from("/tmp/sigma-config"));
        let home = Some(std::ffi::OsString::from("/home/test-user"));

        // Act
        let path = state_path_from(xdg, home).unwrap();

        // Assert
        assert_eq!(
            path,
            PathBuf::from("/tmp/sigma-config/sigmaos/postgresql.json")
        );
    }

    #[test]
    fn config_path_falls_back_to_home_config_directory() {
        // Arrange
        let home = Some(std::ffi::OsString::from("/home/test-user"));

        // Act
        let path = state_path_from(None, home).unwrap();

        // Assert
        assert_eq!(
            path,
            PathBuf::from("/home/test-user/.config/sigmaos/postgresql.json")
        );
    }

    #[test]
    fn config_path_rejects_relative_or_missing_environment() {
        // Arrange / Act
        let relative = state_path_from(Some("relative".into()), None);
        let missing = state_path_from(None, None);

        // Assert
        assert!(relative.is_err());
        assert!(missing.is_err());
    }

    #[test]
    fn config_save_replaces_atomically_and_loads_validated_data() {
        // Arrange
        let (root, path) = temporary_config_path();
        let first = PostgresConfig::new("db-one.local", 5432, "sales", "reader").unwrap();
        let second = PostgresConfig::new("db-two.local", 5433, "archive", "writer").unwrap();

        // Act
        save_to(&path, &first).unwrap();
        save_to(&path, &second).unwrap();
        let loaded = load_from(&path).unwrap();

        // Assert
        assert_eq!(loaded, Some(second));
        let files = fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect::<Vec<_>>();
        assert_eq!(files, vec![std::ffi::OsString::from("postgresql.json")]);
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn config_and_directory_permissions_are_private() {
        use std::os::unix::fs::PermissionsExt;

        // Arrange
        let (root, path) = temporary_config_path();
        let cfg = PostgresConfig::new("localhost", 5432, "app", "sigma").unwrap();

        // Act
        save_to(&path, &cfg).unwrap();
        let file_mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        let dir_mode = fs::metadata(path.parent().unwrap())
            .unwrap()
            .permissions()
            .mode()
            & 0o777;

        // Assert
        assert_eq!(file_mode, 0o600);
        assert_eq!(dir_mode, 0o700);
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn loading_existing_config_repairs_permissions() {
        use std::os::unix::fs::PermissionsExt;

        // Arrange
        let (root, path) = temporary_config_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let cfg = PostgresConfig::new("localhost", 5432, "app", "sigma").unwrap();
        fs::write(&path, serde_json::to_vec(&cfg).unwrap()).unwrap();
        fs::set_permissions(path.parent().unwrap(), fs::Permissions::from_mode(0o755)).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();

        // Act
        let loaded = load_from(&path).unwrap();

        // Assert
        assert_eq!(loaded, Some(cfg));
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            fs::metadata(path.parent().unwrap())
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn config_symlinks_are_rejected() {
        use std::os::unix::fs::symlink;

        // Arrange
        let (root, path) = temporary_config_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let target = root.join("outside.json");
        fs::write(&target, "{}").unwrap();
        symlink(&target, &path).unwrap();

        // Act
        let result = load_from(&path);

        // Assert
        assert!(result.unwrap_err().contains("regular file"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn corrupt_config_is_reported_instead_of_treated_as_absent() {
        // Arrange
        let (root, path) = temporary_config_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "not json").unwrap();

        // Act
        let result = load_from(&path);

        // Assert
        assert!(result.unwrap_err().contains("invalid config"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn invalid_config_values_are_rejected_when_loaded() {
        // Arrange
        let (root, path) = temporary_config_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut cfg = PostgresConfig::new("localhost", 5432, "app", "sigma").unwrap();
        cfg.host = "db.local/path".into();
        fs::write(&path, serde_json::to_vec(&cfg).unwrap()).unwrap();

        // Act
        let result = load_from(&path);

        // Assert
        assert!(result.unwrap_err().contains("invalid config"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn config_with_unknown_fields_is_rejected() {
        // Arrange
        let (root, path) = temporary_config_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            r#"{"host":"localhost","port":5432,"database":"app","username":"sigma","ssl_mode":"prefer","connect_timeout_secs":10,"password":"secret"}"#,
        )
        .unwrap();

        // Act
        let result = load_from(&path);

        // Assert
        assert!(result.unwrap_err().contains("invalid config"));
        fs::remove_dir_all(root).unwrap();
    }
}
