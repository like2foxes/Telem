use anyhow::Result;
use serde::{Deserialize, Serialize};
use toml::Table;
use std::{collections::HashMap, fs, path::PathBuf};

#[derive(Serialize, Deserialize)]
pub struct Configuration {
    pub project: ProjectConf,
    pub actions: HashMap<String, ActionConf>,
    pub workflows: Option<HashMap<String, FlowConf>>,
}

#[derive(Serialize, Deserialize)]
pub struct ProjectConf {
    pub name: String,
    pub path: String,
}

#[derive(Serialize, Deserialize)]
pub struct ActionConf {
    pub command: String,
    pub args: Option<Vec<String>>,
    pub dir: Option<String>,
    pub env: Option<HashMap<String, String>>,
    pub watch: WatchConf,
}

#[derive(Serialize, Deserialize)]
pub struct WatchConf {
    pub pattern: Option<String>,
    pub debounce: Option<u32>,
}

#[derive(Serialize, Deserialize)]
pub struct FlowConf {
    pub description: Option<String>,
    pub actions: Vec<String>,
}

pub struct Config {
    conifguration: Configuration
}

impl Config {
    fn init(path: PathBuf) -> Result<Self>  {
        todo!()
    }
}
const DEFAULT_CONFIG: &str = include_str!("../../../assets/default_telem.toml");
