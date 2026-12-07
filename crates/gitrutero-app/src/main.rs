use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "gitrutero", about = "Pure-Rust cross-platform Git & GitHub Desktop replacement")]
struct Cli {
    /// Optional local repository directory to open on startup
    path: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Git credential helper protocol handler (`get`, `store`, `erase`)
    CredentialHelper {
        operation: String,
    },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    if let Some(Commands::CredentialHelper { operation }) = cli.command {
        gitrutero_git::run_credential_helper(&operation)?;
        return Ok(());
    }

    let initial_repo = cli
        .path
        .or_else(|| std::env::current_dir().ok());

    gitrutero_ui::run_gui(initial_repo)?;
    Ok(())
}
