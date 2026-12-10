
pub mod storage;
pub mod filter;

use rand::distr::Iter;
use rand::random;
use rand::seq::SliceRandom;
use regex::Regex;

use self::storage::Storage;
use self::filter::Filter;

pub struct Dictionary<T> 
    where T: Storage
{
    storage: T,
    words: Vec<String>,
}

impl<T> Dictionary<T> 
    where T: Storage
{
    pub fn new() -> Self {
        let storage = T::default();
        let mut words = storage.load_words().unwrap();
        words.shuffle(&mut rand::rng());

        Dictionary::<T> { 
            storage,
            words
        }
    }

    pub fn words_as_iter<'a>(&'a self, filter: &Filter) -> impl Iterator<Item = &'a String> {
        filter.extract_all(self.words.iter())
    }
}