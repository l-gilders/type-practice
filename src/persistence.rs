
use std::{collections::HashMap, fs };

use serde_json::Value;

use crate::user_config::{self, KeyConfig, UserConfig};

const SAVE_PATH: &str = "./user_config.json";

pub fn save_user_config(user_config: &UserConfig) -> Result<(), ()> {
    if let Ok(str) = serde_json::to_string(user_config) {
    if let Ok(_) = fs::write(SAVE_PATH, str) {
        return Ok(());
    }}

    return Err(())
}

pub fn load_user_config() -> UserConfig {
    if let Ok(raw) = fs::read_to_string(SAVE_PATH) {
    if let Ok(parsed) = serde_json::from_str::<UserConfig>(&raw) {
        return parsed;
    }}

    UserConfig::new()
}