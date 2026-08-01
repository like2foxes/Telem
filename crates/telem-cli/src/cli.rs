use std::{env::current_dir, fs, path};

use anyhow::{Result, anyhow};
use clap::{Args, Parser, Subcommand};

const DEFAULT_CONFIG: &str = "telem.toml";

#[derive(Debug, Parser)]
#[command(author, version, about)]
pub struct CliArgs {
    #[command(subcommand)]
    pub subcommands: Subcommands,
}

#[derive(Debug, Subcommand)]
pub enum Subcommands {
    Config(ConfigArgs),
}

#[derive(Debug, Args)]
pub struct ConfigArgs {
    #[command(subcommand)]
    pub subcommands: ConfigSubcommands,
}

#[derive(Debug, Subcommand)]
pub enum ConfigSubcommands {
    Init,
    Validate,
    Show,
}

pub fn run(args: CliArgs) -> Result<()> {
    match args.subcommands {
        Subcommands::Config(confargs) => match confargs.subcommands {
            ConfigSubcommands::Init => {
                let dir = current_dir()?;
                if let Some(path) = dir.to_str() {
                    println!("working on {}", path);
                } else {
                    println!("nothing");
                }
                fs::File::create_new(dir.join(DEFAULT_CONFIG))?;
            }
            ConfigSubcommands::Validate => todo!(),
            ConfigSubcommands::Show => todo!(),
        },
    }
    Ok(())
}
