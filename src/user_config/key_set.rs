
use std::{collections::{HashMap, HashSet}, hash::Hash};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct KeySet {
    values: HashMap<char, KeyConfig>
}

impl KeySet {
    pub fn new() -> Self {
        KeySet { values: HashMap::new() }
    }

    pub fn all_keys(&self) -> &HashMap<char, KeyConfig> {
        &self.values
    }

    pub fn set_active(&mut self, active: HashSet<char>) {
        for config in self.values.values_mut() {
            config.active = if active.contains(&config.key) {
                true
            } else {
                false
            }
        }
    }

    pub fn active_keys(&self) -> HashSet<KeyConfig> {
        self.values
            .values()
            .into_iter()
            .filter(|&conf| conf.active)
            .map(|conf| conf.clone())
            .collect()
    }

    pub fn toggle_key(&mut self, key: char) {
        let config = self.values.get_mut(&key);
        
        if let Some(config) = config {
            config.active = !config.active;
        }
    }

    pub fn toggle_keys<I>(&mut self, to_toggle: I)
        where I: Iterator<Item = char>
    {
        for key in to_toggle {
            let config = self.values.get_mut(&key);
            
            if let Some(config) = config {
                config.active = !config.active;
            }
        }
    }
}

impl Default for KeySet {
    fn default() -> Self {
        let mut key_set = Self::new();

        let mut adder = | c: char, hand: Hand, finger: Finger | 
            { key_set.values.insert(c, KeyConfig { key: c, active: true, hand_part: HandPart(hand, finger) }); };

        String::from("qaz").as_bytes().iter().for_each(|c| adder(*c as char, Hand::Left, Finger::Pinky));
        String::from("wsx").as_bytes().iter().for_each(|c| adder(*c as char, Hand::Left, Finger::Ring));
        String::from("edc").as_bytes().iter().for_each(|c| adder(*c as char, Hand::Left, Finger::Middle));
        String::from("rfvtgb").as_bytes().iter().for_each(|c| adder(*c as char, Hand::Left, Finger::Index));

        String::from("yhnujm").as_bytes().iter().for_each(|c| adder(*c as char, Hand::Right, Finger::Index));
        String::from("ik").as_bytes().iter().for_each(|c| adder(*c as char, Hand::Right, Finger::Middle));
        String::from("ol").as_bytes().iter().for_each(|c| adder(*c as char, Hand::Right, Finger::Ring));
        String::from("p").as_bytes().iter().for_each(|c| adder(*c as char, Hand::Right, Finger::Pinky));

        key_set
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Clone)]
pub struct KeyConfig {
    pub key: char,
    pub active: bool,
    pub hand_part: HandPart
}

#[derive(Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Clone)]
pub struct HandPart(Hand, Finger);

#[derive(Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Clone)]
pub enum Hand {
    Left = 0,
    Right
}

#[derive(Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Clone)]
pub enum Finger {
    Thumb = 0, 
    Index, 
    Middle, 
    Ring,
    Pinky
}