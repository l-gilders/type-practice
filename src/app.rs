
mod environment;
mod runnable;
mod state;

use std::io::{self, stdout, Write};
use std::thread;
use std::time::Duration;

use termion::async_stdin;
use termion::event::Key;


use crate::app::environment::Environment;
use crate::dictionary::storage::{FileStorage, Storage};
use crate::dictionary::{self, Dictionary};
use crate::terminal::{self, Terminal};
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
    pub fn new(user_config: &'a mut UserConfig) -> Self 
    {
        let terminal = Terminal::new();
        let dictionary = Dictionary::<S>::new();

        let environment: Environment<'a, _> = Environment {
            user_config, terminal, dictionary, 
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