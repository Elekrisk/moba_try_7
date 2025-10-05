use bevy::ecs::component::Component;


pub mod native;

#[derive(Component)]
pub struct Connection {
    conn: xwt_erased::Session
}
