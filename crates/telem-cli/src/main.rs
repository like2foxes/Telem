use anyhow::{Ok, Result};
use clap::Parser;
use telem_cli::cli::{CliArgs, run};

#[tokio::main]
async fn main() -> Result<()> {
    let args = CliArgs::parse();
    if let Err(e) = run(args) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
    Ok(())
}
