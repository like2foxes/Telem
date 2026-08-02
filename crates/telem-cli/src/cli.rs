use std::{env::current_dir, ffi::OsStr, fs, io::Write};

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use telem_core::config::DEFAULT_CONFIG;

const CONFIG_NAME: &str = "telem.toml";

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
                let fullpath = dir.join(CONFIG_NAME);
                let proj_name = extract_project_name(dir);
                let contents =
                    DEFAULT_CONFIG.replace("{project_name}", &proj_name);
                fs::File::create_new(&fullpath)
                    .with_context(|| {
                        format!("File exists: {}", &fullpath.display())
                    })?
                    .write_all(contents.as_bytes())?
            }
            ConfigSubcommands::Validate => todo!(),
            ConfigSubcommands::Show => todo!(),
        },
    }
    Ok(())
}

fn extract_project_name(dir: std::path::PathBuf) -> String {
    dir.file_name()
        .map(|osstr| osstr.to_string_lossy().into_owned())
        .unwrap_or_else(|| "my_project".to_string())
}
