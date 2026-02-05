use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub username: String,
}

pub fn config_path() -> Option<PathBuf> {
    ProjectDirs::from("", "", "rtsh").map(|dirs| dirs.config_dir().join("config.toml"))
}

pub fn load() -> Option<Config> {
    let path = config_path()?;
    let content = fs::read_to_string(path).ok()?;
    toml::from_str(&content).ok()
}

pub fn save(config: &Config) -> io::Result<()> {
    let path = config_path().ok_or_else(|| io::Error::other("cannot determine config path"))?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let content = toml::to_string_pretty(config).map_err(io::Error::other)?;
    fs::write(path, content)
}

pub fn prompt_username() -> io::Result<String> {
    print!("Enter your username: ");
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}
