use bevy::prelude::*;

fn main() {
    let lua = mlua::Lua::new();
    lua.load(std::path::Path::new("./test.lua")).exec().unwrap();
    App::new().add_plugins(DefaultPlugins).run();
}
