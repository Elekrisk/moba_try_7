mod lobby_server;
mod net;

use bevy::prelude::*;
use clap::Parser;

use crate::net::native::new_server;

#[derive(Parser)]
#[command(version)]
struct Options {
    #[arg(long)]
    headless_lobby_server: bool,
}

fn main() {
    let options = Options::parse();

    let mut app = App::new();

    if options.headless_lobby_server {
        app.add_plugins((MinimalPlugins, lobby_server::plugin));
    } else {
        app.add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }));
    }

    new_server();

    app.run();
}
