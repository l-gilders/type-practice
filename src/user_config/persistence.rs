
use std::io;
use std::fs;

use crate::user_config::UserConfig;

const SAVE_PATH: &str = "./user_config.json";

pub fn save_user_config(user_config: &UserConfig) -> Result<(), io::Error> {
    let str = serde_json::to_string_pretty(user_config)?;
    fs::write(SAVE_PATH, str)?;

    Ok(())
}

pub fn load_user_config() -> Result<UserConfig, io::Error> {
    let raw = fs::read_to_string(SAVE_PATH)?;
    let parsed = serde_json::from_str::<UserConfig>(&raw)?;

    Ok(parsed)
}