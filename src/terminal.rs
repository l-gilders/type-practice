
use std::io::stdout;
use std::thread;
use std::sync::mpsc::channel;
use std::sync::mpsc::Receiver;
use std::thread::JoinHandle;
use std::time::Duration;

use termion::async_stdin;
use termion::event::Key;
use termion::raw::IntoRawMode;
use termion::input::TermRead;
use termion::AsyncReader;
use termion::raw::RawTerminal;
use termion::input::Keys;

pub struct Terminal<'a> {
    stdin: Keys<AsyncReader>,
    pub stdout: RawTerminal<std::io::StdoutLock<'a>>,
}

impl<'a> Terminal<'a> {
    pub fn new() -> Self {
        let stdin = async_stdin().keys();
        let stdout = stdout().lock().into_raw_mode().unwrap();

        Terminal { stdin, stdout }
    }

    pub fn next(&mut self) -> Key {
        loop {
            if let Some(Ok(key)) = self.stdin.next() {
                return key
            }
        }
    }

    pub fn try_next(&mut self) -> Option<Key> {
        if let Some(Ok(key)) = self.stdin.next() {
            Some(key)
        } else {
            None
        }
    }
}