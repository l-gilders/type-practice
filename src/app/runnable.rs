
pub mod config_page;
pub mod type_page;

use std::io;

use crate::dictionary::storage::Storage;
use crate::app::environment::Environment;
use super::state::State;

pub trait Runnable {
    fn run<S>(environment: &mut Environment<S>) -> Result<State, io::Error>
        where S: Storage;
}