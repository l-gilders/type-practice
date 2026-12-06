use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct UserConfig {
    pub key_set: HashMap<char, KeyConfig>
}

impl UserConfig {
    pub fn new() -> Self {
        UserConfig { key_set: HashMap::new() }
    }

    pub fn default() -> Self {
        let mut config = Self::new();
        let key_set = &mut config.key_set;

        let mut adder = | c: char, hand: Hand, finger: Finger | 
            { key_set.insert(c, KeyConfig { active: true, hand, finger }); };

        String::from("qaz").as_bytes().iter().for_each(|c| adder(*c as char, Hand::Left, Finger::Pinky));
        String::from("wsx").as_bytes().iter().for_each(|c| adder(*c as char, Hand::Left, Finger::Ring));
        String::from("edc").as_bytes().iter().for_each(|c| adder(*c as char, Hand::Left, Finger::Middle));
        String::from("rfvtgb").as_bytes().iter().for_each(|c| adder(*c as char, Hand::Left, Finger::Index));

        String::from("yhnujm").as_bytes().iter().for_each(|c| adder(*c as char, Hand::Right, Finger::Index));
        String::from("ik").as_bytes().iter().for_each(|c| adder(*c as char, Hand::Right, Finger::Middle));
        String::from("ol").as_bytes().iter().for_each(|c| adder(*c as char, Hand::Right, Finger::Ring));
        String::from("p").as_bytes().iter().for_each(|c| adder(*c as char, Hand::Right, Finger::Pinky));

        config
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct KeyConfig {
    pub active: bool,
    pub hand: Hand,
    pub finger: Finger
}

#[derive(Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Hand {
    Left = 0,
    Right
}

#[derive(Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Finger {
    Thumb = 0, 
    Index, 
    Middle, 
    Ring,
    Pinky
}