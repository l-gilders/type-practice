
mod app;
mod user_config;
mod dictionary;

use std::io;

use crate::app::App;
use crate::user_config::persistence::{ save_user_config, load_user_config };
use crate::dictionary::Dictionary;
use crate::dictionary::storage::FileStorage;

fn main() -> Result<(), io::Error> {
    let mut user_config = load_user_config()?;
    let dictionary = Dictionary::<FileStorage>::new();

    let mut app = App::new(
        &mut user_config,
        &dictionary,
    );
    
    app.run()?;
    drop(app);

    save_user_config(&user_config)?;

    Ok(())
}
