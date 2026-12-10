
pub mod key_set;
pub mod persistence;

use std::collections::{HashMap, HashSet};
use serde::{Deserialize, Serialize};

use crate::dictionary::filter::Filter;

use self::key_set::KeySet;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct UserConfig {
    pub key_set: KeySet
}

impl UserConfig {
    pub fn new() -> Self {
        UserConfig { key_set: KeySet::new() }
    }
    
    pub fn create_filter(&self) -> Filter {
        let set = self.key_set
            .active_keys()
            .iter()
            .map(|key| key.key)
            .collect::<HashSet<char>>();

        Filter::new(&set, true)
    }
}
