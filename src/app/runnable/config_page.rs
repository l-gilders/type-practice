
use std::collections::HashMap;
use std::io;
use std::io::Write;

use termion::event::Key;

use crate::app::environment::Environment;
use crate::app::state::State;
use crate::dictionary::storage::Storage;
use crate::terminal::Terminal;
use crate::user_config::UserConfig;
use super::Runnable;

use crate::user_config::key_set::KeyConfig;

pub struct ConfigPage {

}

impl Runnable for ConfigPage {
    fn run<S>(environment: &mut Environment<S>) -> Result<State, io::Error>
        where S: Storage
    {
        let mut keyboard = KeyBoard::default(environment.user_config);
        Self::layout(&mut environment.terminal)?;

        let transition = loop {        
            write!(
                environment.terminal.stdout, 
                "{}{}{}",
                termion::cursor::Goto(1, 5),
                termion::clear::AfterCursor,
                keyboard.to_string()
            )?;
            environment.terminal.stdout.flush()?;

            let input = environment.terminal.next();

            match input {
                Key::Char(c) => keyboard.toggle_key(c),
                Key::Ctrl('q') => break State::Stop,
                Key::Ctrl('t') => break State::Run,
                _ => ()
            }
        };

        keyboard.write_config(&mut environment.user_config);
        Ok(transition)
    }
}

impl ConfigPage {
    fn layout(terminal: &mut Terminal) -> Result<(), io::Error> {
        let title = "Config\r\nCTRL + Q: exit\r\nCTRL + T: toggle edit/practice";

        write!(
            terminal.stdout,
            "{}{}{}",
            termion::clear::All,
            termion::cursor::Goto(1, 1),
            title,
        )?;
        terminal.stdout.flush()?;

        Ok(())
    }
}

struct KeyBoard {
    slots: Vec<Vec<KeyConfig>>,
    bindings: HashMap<char, (usize, usize)>
}

impl KeyBoard {
    fn default(user_config: &UserConfig) -> Self {
        let keys = user_config.key_set.all_keys();
        let get_config = |c: char| keys.get(&c).unwrap().clone();
        let mut bindings = HashMap::new();

        let mut parse_row = |row: String, row_index: usize| {
            let mut col_index = 0;

            row.chars()
                .into_iter()
                .map(|c| {
                    bindings.insert(c, (col_index, row_index));
                    col_index += 1;

                    get_config(c)
                })
                .collect::<Vec<KeyConfig>>()
        };

        let slots: Vec<Vec<_>> = Vec::from([
            parse_row(String::from("qwertyuiop"), 0),
            parse_row(String::from("asdfghjkl"), 1),
            parse_row(String::from("zxcvbnm"), 2),
        ]);

        Self { slots, bindings }
    }

    fn to_string(&self) -> String {
        let mut str = String::new();

        let mut add_row = | row: &Vec<KeyConfig>, offset: u32 | {
            for _ in 0..offset { str.push(' ') }

            for c in row {
                str.push(if c.active { c.key } else { ' ' });
                str.push(' ');
            };

            str.push_str("\r\n");
        };

        add_row(&self.slots[0], 0);
        add_row(&self.slots[1], 1);
        add_row(&self.slots[2], 2);

        str
    }

    fn write_config(&self, user_config: &mut UserConfig) {
        user_config.key_set.set_active(
            self.slots
                .iter()
                .flatten()
                .filter(|c| c.active)
                .map(|c| c.key)
                .collect()
        );
    }

    fn toggle_key(&mut self, key: char) {
        if let Some((c, r)) = self.bindings.get(&key) {
            self.slots[*r][*c].active = !self.slots[*r][*c].active;
        }
    }
}