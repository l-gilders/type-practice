
use std::{collections::HashSet, fs::copy, hash::Hash};

use rand::distr::Iter;
use regex::Regex;

pub struct Filter {
    regex: Regex
}

impl Filter {
    pub fn new(set: &HashSet<char>, allow: bool) -> Self {
        let standard_set = Self::get_standard_set();

        let allowed: HashSet<char> = if allow { 
            set.intersection(&standard_set).copied().collect()
        } else { 
            set.difference(&standard_set).copied().collect()
        };

        let regex_str = format!(
            "^[{}]*$",
            String::from_iter(allowed.iter())
        );

        Filter {
            regex: Regex::new(&regex_str[..]).unwrap()
        }
    }

    pub fn extract_all<'a, I>(&self, data: I) -> impl Iterator<Item = &'a String>
        where I: Iterator<Item = &'a String>
    {
        data.take(25000).filter(|str| self.regex.is_match(*str)).into_iter()
    }

    pub fn get_standard_set() -> HashSet<char> {
        HashSet::from_iter('a'..'z')
    }
}
