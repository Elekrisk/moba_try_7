#![feature(mpmc_channel)]
#![feature(default_field_values)]

mod lobby_server;
mod net;
mod main_menu;
mod config;

use bevy::prelude::*;
use clap::Parser;

#[derive(Parser)]
#[command(version)]
struct Options {
    #[command(subcommand)]
    subcommand: Option<Subcommand>
}

#[derive(clap::Subcommand)]
enum Subcommand {
    Game(Game),
    Server(Server),
    LobbyServer(LobbyServer)
}

#[derive(clap::Args)]
struct Game {

}

#[derive(clap::Args)]
struct Server {

}

#[derive(clap::Args)]
struct LobbyServer {

}

fn main() {
    let options = Options::parse();
    let config = config::read_config().unwrap();

    println!("{config:?}");

    return;

    let mut app = App::new();

    // if headless {
    //     app.add_plugins(MinimalPlugins);
    // } else {
        app.add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }));
    // }

    app.add_plugins(lobby_server::plugin);


    app.run();
}
