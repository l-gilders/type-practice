
mod file_storage;

use std::io::Error;

pub use file_storage::FileStorage;

pub trait Storage: Default {
    fn load_words(&self) -> Result<Vec<String>, Error>;
}