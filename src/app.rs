
use std::collections::HashSet;
use std::io::{ self, Read, Write, stdout, stdin };
use std::io::Bytes;

use termion::{AsyncReader, async_stdin};
use termion::raw::IntoRawMode;
use termion::raw::RawTerminal;
use termion::event::Key;
use termion::input::{Keys, TermRead};

use crate::user_config::{Finger, Hand, UserConfig};
use crate::input_channel::InputChannel;
use crate::helper::generate_str;

pub struct App<'a> {
    user_config: &'a mut UserConfig,
    input_channel: InputChannel,

    stdin: Keys<AsyncReader>,
    stdout: RawTerminal<std::io::StdoutLock<'a>>
}

impl<'a> App<'a> {
    pub fn new(user_config: &'a mut UserConfig) -> Self {
        App{ 
            user_config,
            input_channel: InputChannel::new(),
            stdin: async_stdin().keys(),
            stdout: stdout().lock().into_raw_mode().unwrap()
        }
    }

    pub fn run(&mut self) -> Result<(), ()> {
        let min_len = 5;
        let max_len = 12;

        let active_hands = HashSet::from([Hand::Right]);
        let active_fingers = HashSet::from([Finger::Index, Finger::Middle, Finger::Pinky, Finger::Ring]);
        
        let mut chars: Vec<u8> = Vec::new();

        self.user_config.key_set.iter().for_each(|(c, x)| 
            if x.active &&
               active_hands.contains(&x.hand) &&
               active_fingers.contains(&x.finger) {
                chars.push(*c as u8);
            }
        );
        
        if chars.len() == 0 { panic!("At least one character needs to be active. ") }

        let generate_str = || generate_str(min_len, max_len, chars.as_slice());
        let mut current = generate_str();

        loop {
            let next = generate_str();

            write!(
                self.stdout,
                "{}{}{}{}{}",
                termion::clear::All,
                termion::cursor::Goto(1, 1),
                current, next,
                termion::cursor::Goto(1, 2),
            ).unwrap();

            self.stdout.flush().unwrap();

            if !self.complete_word(&current) {
                break;
            }

            current = next;
        }

        Ok(())
    }

    fn complete_word(&mut self, word: &str) -> bool {
        if word.len() == 0 {
            return true;
        }

        let mut i: usize = 0;
        let word = word.as_bytes();

        loop {
            if let Some(Ok(key)) = self.stdin.next() {
                match key {
                    Key::Ctrl('c') => return false,
                    Key::Char(c) => {
                        if c == word[i] as char {
                            write!(
                                self.stdout, "{c}"
                            ).unwrap();
                            
                            i += 1;

                            if i >= word.len() {
                                break;
                            }

                            self.stdout.flush().unwrap();
                        }
                    },
                    _ => ()
                }
            }
        }

        return true;
    }
}