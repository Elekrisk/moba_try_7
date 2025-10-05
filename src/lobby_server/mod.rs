use std::{
    sync::mpmc::{Receiver, Sender},
    time::Duration,
};

use anyhow::bail;
use bevy::{ecs::{lifecycle::HookContext, world::DeferredWorld}, platform::collections::HashMap, prelude::*};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use wtransport::endpoint::IncomingSession;

use crate::net::{self, ReadMessage, WriteMessage};

pub fn plugin(app: &mut App) {
    app.init_resource::<LobbyIdToEntity>();
    app.add_systems(Startup, setup_lobby_server);
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Component)]
#[component(immutable)]
#[component(on_insert = LobbyId::on_insert)]
#[component(on_remove = LobbyId::on_remove)]
pub struct LobbyId(Uuid);

impl LobbyId {
    fn on_insert(mut world: DeferredWorld, ctx: HookContext) {
        let value = *world.get::<Self>(ctx.entity).unwrap();
        world.resource_mut::<LobbyIdToEntity>().0.insert(value, ctx.entity);
    }
    fn on_remove(mut world: DeferredWorld, ctx: HookContext) {
        let value = *world.get::<Self>(ctx.entity).unwrap();
        world.resource_mut::<LobbyIdToEntity>().0.remove(&value);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Component)]
pub struct PlayerId(Uuid);

#[derive(Resource, Default)]
struct LobbyIdToEntity(HashMap<LobbyId, Entity>);

#[cfg(not(target_family = "wasm"))]
fn setup_lobby_server(mut commands: Commands) {
    let (s, r) = std::sync::mpmc::channel();
    let (s2, r2) = std::sync::mpmc::channel();

    let s3 = s2.clone();
    let r3 = r.clone();

    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        let s = s3.clone();
        let r = r3.clone();

        runtime.block_on(async move {
            let server = net::setup_server(57654);

            loop {
                let incoming = server.endpoint.accept().await;

                let s = s.clone();
                let r = r.clone();

                tokio::task::spawn(async { handle_incoming(incoming, s, r).await });
            }
        });
    });

    commands.insert_resource(LobbyServerHandle { send: s, recv: r2 });
}

async fn handle_incoming(
    incoming: IncomingSession,
    send: Sender<LobbyServerEvent>,
    recv: Receiver<LobbyServerCtl>,
) -> anyhow::Result<()> {
    let conn = incoming.await?;

    let conn = conn.accept().await?;

    let (mut send, mut recv) = tokio::time::timeout(Duration::from_secs(5), conn.accept_bi()).await??;

    let MessageToLobbyServer::Hello = recv.read_message::<MessageToLobbyServer>().await? else {
        bail!("First message wasn't hello");
    };

    send.write_message(&MessageFromLobbyServer::Hello).await?;

    Ok(())
}

#[derive(Resource)]
struct LobbyServerHandle {
    send: Sender<LobbyServerCtl>,
    recv: Receiver<LobbyServerEvent>,
}

enum LobbyServerCtl {
    Message(PlayerId, MessageFromLobbyServer),
}

#[derive(Serialize, Deserialize)]
enum MessageToLobbyServer {
    Hello,
    RequestNameChange(String),
}

enum LobbyServerEvent {
    NewConnection(PlayerId),
    Message(PlayerId, MessageToLobbyServer),
}

#[derive(Serialize, Deserialize)]
enum MessageFromLobbyServer {
    Hello,
}
