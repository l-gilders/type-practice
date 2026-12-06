
use termion::raw::IntoRawMode;

use std::io::{Write, stdout};
use std::thread;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;

pub struct InputChannel {
    rx: Receiver<String>
}

impl InputChannel {
    pub fn new() -> InputChannel {
        let (tx, rx) = mpsc::channel();
        
        InputChannel { rx }
    }

    pub fn get_receiver(&self) -> &Receiver<String> {
        &self.rx
    }
}