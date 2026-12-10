
use termion::AsyncReader;
use termion::raw::RawTerminal;
use termion::input::Keys;

use crate::dictionary::Dictionary;
use crate::dictionary::storage::Storage;
use crate::user_config::UserConfig;

pub struct Environment<'a, S> 
    where S: Storage
{
    pub user_config: &'a mut UserConfig,
    pub dictionary: &'a Dictionary<S>,

    pub stdin: Keys<AsyncReader>,
    pub stdout: RawTerminal<std::io::StdoutLock<'a>>,
}