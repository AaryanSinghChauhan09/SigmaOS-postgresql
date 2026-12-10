use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static TEST_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn config_home() -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "sigmaos-postgresql-cli-{}-{}",
        std::process::id(),
        TEST_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&path).unwrap();
    path
}

fn run(config_home: &Path, password: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sigmaos-postgresql"))
        .env("XDG_CONFIG_HOME", config_home)
        .env("PGPASSWORD", password)
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn cli_saves_private_config_and_prints_password_free_uri() {
    // Arrange
    let home = config_home();

    // Act
    let configured = run(
        &home,
        "secret-value",
        &[
            "set",
            "host",
            "db.local",
            "port",
            "5432",
            "db",
            "analytics",
            "user",
            "reader",
        ],
    );
    let dsn = run(&home, "secret-value", &["dsn"]);
    let path = home.join("sigmaos/postgresql.json");
    let contents = fs::read_to_string(&path).unwrap();

    // Assert
    assert!(configured.status.success());
    assert!(dsn.status.success());
    assert!(String::from_utf8(dsn.stdout)
        .unwrap()
        .contains("postgresql://reader@db.local:5432/analytics"));
    assert!(!contents.contains("secret-value"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn cli_reports_corrupt_state_and_set_recovers_atomically() {
    // Arrange
    let home = config_home();
    let config_dir = home.join("sigmaos");
    fs::create_dir_all(&config_dir).unwrap();
    fs::write(config_dir.join("postgresql.json"), "not json").unwrap();

    // Act
    let status = run(&home, "", &["status"]);
    let set = run(
        &home,
        "",
        &[
            "set",
            "host",
            "localhost",
            "port",
            "5432",
            "db",
            "app",
            "user",
            "sigma",
        ],
    );
    let recovered_status = run(&home, "", &["status"]);

    // Assert
    assert!(!status.status.success());
    assert!(String::from_utf8(status.stderr)
        .unwrap()
        .contains("invalid config"));
    assert!(set.status.success());
    assert!(recovered_status.status.success());
    assert!(fs::read_to_string(config_dir.join("postgresql.json"))
        .unwrap()
        .contains("localhost"));
    fs::remove_dir_all(home).unwrap();
}
