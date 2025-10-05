use bevy::{platform::collections::HashMap, prelude::*};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub fn plugin(app: &mut App) {
    
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Component)]
pub struct LobbyId(Uuid);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Component)]
pub struct PlayerId(Uuid);

struct LobbyIdToEntity(HashMap<LobbyId, Entity>);

fn setup_lobby_server(mut commands: Commands) {
    
}
