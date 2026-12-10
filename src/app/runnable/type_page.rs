
use std::io::Write;
use std::io;

use termion::event::Key;

use crate::app::environment::Environment;
use crate::app::state::State;
use crate::dictionary::storage::Storage;

use super::Runnable;

pub struct TypePage { }

impl Runnable for TypePage {
    fn run<S>(environment: &mut Environment<S>) -> Result<State, io::Error>
        where S: Storage
    {
        let filter = environment.user_config.create_filter();
        let mut words = environment.dictionary
            .words_as_iter(&filter);

        let mut next_word = || {
            let mut next = words.next().unwrap().clone();
            next.push(' ');
            next
        };

        let mut current = next_word();

        loop {
            let next = next_word();

            write!(
                environment.stdout,
                "{}{}{}{}{}",
                termion::clear::All,
                termion::cursor::Goto(1, 1),
                current, next,
                termion::cursor::Goto(1, 2),
            )?;

            environment.stdout.flush()?;

            if let Some(transition) = Self::complete_word(&current, environment)? {
                return Ok(transition);
            }

            current = next;
        }
    }
}

impl TypePage {
    fn complete_word<S>(word: &str, environment: &mut Environment<S>) -> Result<Option<State>, io::Error> 
        where S: Storage
    {
        if word.len() == 0 {
            return Ok(None);
        }

        let mut word = word.as_bytes().iter();
        let mut print_char = |c: char| -> Result<(), io::Error> {
            write!(
                environment.stdout, "{c}"
            )?;

            environment.stdout.flush()
        };

        loop {
            let next = if let Some(c) = word.next() { 
                c
            } else { 
                break; 
            }.clone() as char;

            'hold: loop {
                let input = if let Some(Ok(input)) = environment.stdin.next() {
                    input
                } else {
                    continue 'hold;
                };

                match input {
                    Key::Char(c) => if c == next { 
                        print_char(next)?; 
                        break 'hold;
                    },
                    Key::Ctrl('q') => return Ok(Some(State::Stop)),
                    Key::Ctrl('t') => return Ok(Some(State::Config)),
                    _ => ()
                }
            }
        }

        Ok(None)
    }
}