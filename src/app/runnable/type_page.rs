
use std::collections::VecDeque;
use std::io::Write;
use std::{env, io};

use termion::event::Key;

use crate::app::environment::Environment;
use crate::app::state::State;
use crate::dictionary::Dictionary;
use crate::dictionary::storage::Storage;
use crate::terminal::{self, Terminal};

use super::Runnable;

const WORD_QUEUE_LEN: u32 = 5;

pub struct TypePage { }

impl Runnable for TypePage {
    fn run<S>(environment: &mut Environment<S>) -> Result<State, io::Error>
        where S: Storage
    {
        let filter = environment.user_config.create_filter();
        let dictionary = &environment.dictionary;
        let words = dictionary.words_as_iter(&filter);

        let mut word_queue = WordQueue::new(words);

        Self::layout(&mut environment.terminal)?;

        loop {
            let all_words = word_queue.all();

            write!(
                environment.terminal.stdout,
                "{}{}{}{}",
                termion::cursor::Goto(1, 5),
                termion::clear::AfterCursor,
                all_words,
                termion::cursor::Goto(1, 6),
            )?;
            environment.terminal.stdout.flush()?;
            
            let current = word_queue.front();

            if let Some(transition) = Self::complete_word(current, &mut environment.terminal)? {
                return Ok(transition);
            }

            word_queue.cycle();
        }
    }
}

impl TypePage {
    fn layout(terminal: &mut Terminal) -> Result<(), io::Error> {
        let title = "Type Practice App\r\nCTRL + Q: exit\r\nCTRL + T: toggle edit/practice";

        write!(
            terminal.stdout,
            "{}
             {}{}",
            termion::clear::All,
            termion::cursor::Goto(1, 1),
            title,
        )?;

        Ok(())
    }

    fn complete_word(word: &str, terminal: &mut Terminal) -> Result<Option<State>, io::Error> {
        if word.len() == 0 {
            return Ok(None);
        }

        let mut word = word.as_bytes().iter();

        loop {
            let next = if let Some(c) = word.next() { 
                c
            } else { 
                break; 
            }.clone() as char;

            'hold: loop {
                let input = terminal.next();

                match input {
                    Key::Char(c) => if c == next {
                        write!(
                            terminal.stdout, "{}", c
                        )?;
                        terminal.stdout.flush()?;
                        break 'hold
                    },
                    Key::Ctrl('q') => return Ok(Some(State::Stop)),
                    Key::Ctrl('t') => return Ok(Some(State::Config)),
                    _ => ()
                }
            }
        }
 
        // CHANGE THIS YOU BASTARD
        loop {
            let input = terminal.next();

            match input {
                Key::Char(' ') => break,
                Key::Ctrl('q') => return Ok(Some(State::Stop)),
                Key::Ctrl('t') => return Ok(Some(State::Config)),
                _ => ()
            }
        }

        Ok(None)
    }
}

pub struct WordQueue<'a, I>
    where I: Iterator<Item = &'a String>
{
    words: I,
    queue: VecDeque<&'a String>
}

impl<'a, I> WordQueue<'a, I> 
    where I: Iterator<Item = &'a String>
{
    pub fn new(mut words: I) -> Self {
        let mut queue = VecDeque::new();
        
        for _ in 0..WORD_QUEUE_LEN {
            queue.push_back(words.next().unwrap());
        }

        Self{ words, queue }
    }

    pub fn front(&self) -> &str {
        self.queue.front().unwrap()
    }

    pub fn all(&self) -> String {
        let mut all = String::new();

        for s in self.queue.iter() {
            all.push_str(&format!("{s} "))
        }

        all
    }

    pub fn cycle(&mut self) {
        self.queue.pop_front();
        self.queue.push_back(self.words.next().unwrap());
    }
}