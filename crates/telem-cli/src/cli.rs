use anyhow::Result;
use clap::{Args, Parser, Subcommand};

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
        Subcommands::Config(confargs) => {
            match confargs.subcommands {
                ConfigSubcommands::Init => {
                    todo!()
                }
                ConfigSubcommands::Validate => todo!(),
                ConfigSubcommands::Show => todo!(),
            }
        }
    }
    Ok(())
}
