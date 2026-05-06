//! Camoufox CLI — manage browser installations and launch server.

mod commands;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "camoufox", about = "Manage Camoufox browser installations")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Sync available versions from remote repositories
    Sync,
    /// Set the active Camoufox version
    Set {
        /// Version specifier (e.g. "official/stable", "official/prerelease")
        specifier: Option<String>,
    },
    /// Install the active version, or a specific version
    Fetch {
        /// Specific version to fetch
        specifier: Option<String>,
    },
    /// List installed or available versions
    List {
        /// Show all available versions (not just installed)
        #[arg(long)]
        all: bool,
    },
    /// Remove downloaded data
    Remove {
        /// Specific version to remove
        specifier: Option<String>,
        /// Skip confirmation prompt
        #[arg(short = 'y', long)]
        yes: bool,
    },
    /// Print the current active version
    Active,
    /// Print the install directory path
    Path,
    /// Display version and package info
    Version,
    /// Launch a Playwright server
    Server {
        /// Port to listen on
        #[arg(short, long, default_value = "0")]
        port: u16,
    },
    /// Open Camoufox with Playwright inspector
    Test {
        /// URL to open
        url: Option<String>,
    },
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .init();

    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Sync => commands::sync().await,
        Commands::Set { specifier } => commands::set(specifier).await,
        Commands::Fetch { specifier } => commands::fetch(specifier).await,
        Commands::List { all } => commands::list(all).await,
        Commands::Remove { specifier, yes } => commands::remove(specifier, yes).await,
        Commands::Active => commands::active().await,
        Commands::Path => commands::path().await,
        Commands::Version => commands::version().await,
        Commands::Server { port } => commands::server(port).await,
        Commands::Test { url } => commands::test(url).await,
    };

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
