
use crate::dictionary::Dictionary;
use crate::dictionary::storage::Storage;
use crate::terminal::Terminal;
use crate::user_config::UserConfig;

pub struct Environment<'a, S> 
    where S: Storage
{
    pub user_config: &'a mut UserConfig,
    pub terminal: Terminal<'a>,
    pub dictionary: Dictionary<S>,
}