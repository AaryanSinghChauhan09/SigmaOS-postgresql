use clap::{Parser, Subcommand};
use sigmaos_postgresql::PostgresConfig;
use std::process;

#[derive(Parser)]
#[command(name = "sigmaos-postgresql", about = "PostgreSQL connection config & DSN builder")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Build a JDBC URL
    Jdbc {
        #[arg(default_value = "localhost")]
        host: String,
        #[arg(default_value_t = 5432)]
        port: u16,
        #[arg(default_value = "sigmaos")]
        database: String,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Jdbc { host, port, database } => {
            let cfg = PostgresConfig::new(host, port, database, "sigma").unwrap_or_else(|e| {
                eprintln!("Error: {}", e);
                process::exit(1);
            });
            println!("{}", cfg.to_jdbc_url());
        }
    }
}
