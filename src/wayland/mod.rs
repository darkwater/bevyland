use std::sync::Arc;

use bevy::prelude::*;
use smithay::{
    delegate_compositor,
    reexports::wayland_server::{
        Client, Display, ListeningSocket,
        backend::{ClientData, ClientId, DisconnectReason},
        protocol::wl_surface::WlSurface,
    },
    wayland::compositor::{CompositorClientState, CompositorHandler, CompositorState},
};

use crate::utils::{Comp, Singleton};

pub struct WaylandPlugin;

#[derive(Resource)]
pub struct WaylandState {
    compositor: CompositorState,
    // xdg_shell: XdgShellState,
}

impl Plugin for WaylandPlugin {
    fn build(&self, app: &mut App) {
        let display = Display::<WaylandState>::new().expect("Failed to create Wayland display");
        let listener =
            ListeningSocket::bind_auto("wayland", 0..32).expect("Failed to bind Wayland socket");

        let state = WaylandState {
            compositor: CompositorState::new::<WaylandState>(&display.handle()),
            // xdg_shell: XdgShellState::new::<WorldDispatch>(&display.handle()),
        };

        app.insert_resource(state)
            .insert_resource(Singleton(listener))
            .insert_resource(Singleton(display))
            .add_systems(First, pump_events);
    }
}

fn pump_events(
    mut state: ResMut<WaylandState>,
    listener: ResMut<Singleton<ListeningSocket>>,
    mut display: ResMut<Singleton<Display<WaylandState>>>,
    mut commands: Commands,
) {
    loop {
        match listener.accept() {
            Ok(Some(stream)) => {
                match display
                    .handle()
                    .insert_client(stream, Arc::new(WaylandClientState::default()))
                {
                    Ok(client) => {
                        commands.spawn(Comp(client));
                    }
                    Err(error) => log::warn!("failed to initialize a Wayland client: {error}"),
                }
            }
            Ok(None) => break,
            Err(error) => {
                warn!("failed to accept a Wayland client: {error}");
                break;
            }
        };
    }

    if let Err(error) = display.dispatch_clients(&mut *state) {
        warn!("failed to dispatch Wayland clients: {error}");
    }
    if let Err(error) = display.flush_clients() {
        warn!("failed to flush Wayland clients: {error}");
    }
}

impl CompositorHandler for WaylandState {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor
    }

    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        &client
            .get_data::<WaylandClientState>()
            .expect("all clients are initialized with WaylandClientState")
            .compositor_state
    }

    fn commit(&mut self, surface: &WlSurface) {
        debug!("Wayland surface committed: {surface:?}");
    }
}

delegate_compositor!(WaylandState);

#[derive(Default)]
struct WaylandClientState {
    compositor_state: CompositorClientState,
}

impl ClientData for WaylandClientState {
    fn initialized(&self, client_id: ClientId) {
        debug!("Wayland client initialized: {client_id:?}");
    }

    fn disconnected(&self, client_id: ClientId, reason: DisconnectReason) {
        debug!("Wayland client disconnected: {client_id:?} ({reason:?})");
    }
}
