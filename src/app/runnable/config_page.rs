
use std::io;

use crate::app::environment::Environment;
use crate::app::state::State;
use crate::dictionary::storage::Storage;
use super::Runnable;


pub struct ConfigPage {

}

impl Runnable for ConfigPage {
    fn run<S>(environment: &mut Environment<S>) -> Result<State, io::Error>
        where S: Storage
    {
        Ok(State::Config)
    }
}