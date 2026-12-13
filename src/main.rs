
mod app;
mod user_config;
mod dictionary;
mod terminal;

use std::time::Duration;
use std::{io, thread};

use termion::event::Key;
use std::io::Write;
use crate::app::App;
use crate::terminal::Terminal;
use crate::user_config::UserConfig;
use crate::user_config::persistence::{ save_user_config, load_user_config };
use crate::dictionary::Dictionary;
use crate::dictionary::storage::{FileStorage, Storage};

fn main() -> Result<(), io::Error> {
    let mut user_config = load_user_config()?;

    let mut app = App::<FileStorage>::new(&mut user_config);
    app.run()?;
    drop(app);
    
    save_user_config(&user_config)?;
    Ok(())
}
