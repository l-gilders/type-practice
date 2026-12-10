
mod environment;
mod runnable;
mod state;

use std::io::{self, stdout};

use termion::async_stdin;
use termion::raw::IntoRawMode;
use termion::input::TermRead;

use crate::app::environment::Environment;
use crate::dictionary::storage::Storage;
use crate::dictionary::Dictionary;
use crate::user_config::UserConfig;

use self::state::State;
use self::runnable::Runnable;
use self::runnable::config_page::ConfigPage;
use self::runnable::type_page::TypePage;

pub struct App<'a, S>
    where S: Storage
{
    environment: Environment<'a, S>,
    state: State
}

impl<'a, S> App<'a, S> 
    where S: Storage
{
    pub fn new(user_config: &'a mut UserConfig, dictionary: &'a Dictionary<S>) -> Self 
    {
        let stdin = async_stdin().keys();
        let stdout = stdout().lock().into_raw_mode().unwrap();

        let environment = Environment {
            user_config, dictionary, stdin, stdout
        };

        App{ 
            environment,

            state: State::Idle,
        }
    }

    pub fn run(&mut self) -> Result<(), io::Error> {
        self.state = State::Run;
        
        'app: loop {
            let result = match self.state {
                State::Stop   => break 'app,
                State::Run    => self.run_program::<TypePage>(),
                State::Config => self.run_program::<ConfigPage>(),
                State::Idle   => panic!("App is idle"),
            };
            
            result?;
        }

        Ok(())
    }

    fn run_program<R>(&mut self) -> Result<(), io::Error> 
        where R: Runnable
    {
        self.state = R::run(&mut self.environment)?;

        Ok(())
    }
}