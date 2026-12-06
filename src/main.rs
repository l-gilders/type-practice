
mod app;
mod user_config;
mod persistence;
mod input_channel;
mod helper;

use std::io::stdout;

use crate::app::App;
use crate::persistence::{ save_user_config, load_user_config };

fn main() -> Result<(), ()>{
    let mut user_config = user_config::UserConfig::default();

    let mut app: App = App::new(
        &mut user_config
    );
    
    if let Err(err) = app.run() {
        return Err(err);
    }
    drop(app);

    save_user_config(&user_config);

    Ok(())
}
