mod handlers;
mod dispatch_utils;

use std::sync::Arc;

use bevy::prelude::*;
use smithay::{
    input::SeatState,
    reexports::wayland_server::{Display, ListeningSocket},
    wayland::{
        compositor::{CompositorClientState, CompositorState},
        shell::xdg::XdgShellState,
        shm::ShmState,
    },
};

use crate::utils::{Comp, Singleton};

pub struct WaylandPlugin;

impl Plugin for WaylandPlugin {
    fn build(&self, app: &mut App) {
        let display = Display::<WorldDispatch>::new().expect("Failed to create Wayland display");
        let listener =
            ListeningSocket::bind_auto("wayland", 0..32).expect("Failed to bind Wayland socket");

        let state = WaylandState {
            compositor: CompositorState::new::<WorldDispatch>(&display.handle()),
            seat: SeatState::new(),
            shm: ShmState::new::<WorldDispatch>(&display.handle(), []),
            xdg_shell: XdgShellState::new::<WorldDispatch>(&display.handle()),
        };

        app.insert_resource(Singleton(display.handle()))
            .insert_resource(WaylandResource { state, display, listener })
            .add_systems(First, pump_events);
    }
}

fn pump_events(world: &mut World) {
    world.resource_scope(|world, mut wayland: Mut<WaylandResource>| {
        let WaylandResource { state, display, listener } = &mut *wayland;

        loop {
            match listener.accept() {
                Ok(Some(stream)) => {
                    match display
                        .handle()
                        .insert_client(stream, Arc::new(WaylandClientState::default()))
                    {
                        Ok(client) => {
                            world.spawn(Comp(client));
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

        if let Err(error) =
            display.dispatch_clients(&mut unsafe { WorldDispatch::new(&mut *state, world) })
        {
            warn!("failed to dispatch Wayland clients: {error}");
        }
        if let Err(error) = display.flush_clients() {
            warn!("failed to flush Wayland clients: {error}");
        }
    });
}

#[derive(Resource)]
pub struct WaylandResource {
    pub state: WaylandState,
    pub display: Display<WorldDispatch>,
    pub listener: ListeningSocket,
}

pub struct WaylandState {
    compositor: CompositorState,
    seat: SeatState<WorldDispatch>,
    shm: ShmState,
    xdg_shell: XdgShellState,
}

#[derive(Default)]
struct WaylandClientState {
    compositor_state: CompositorClientState,
}

mod erased {
    pub struct ErasedStuff {
        state: *mut super::WaylandState,
        world: *mut bevy::prelude::World,
    }
    impl ErasedStuff {
        pub unsafe fn new(
            state: *mut super::WaylandState,
            world: *mut bevy::prelude::World,
        ) -> Self {
            Self { state, world }
        }
        pub fn state_mut(&mut self) -> &mut super::WaylandState {
            unsafe { &mut *self.state }
        }
        pub fn world_mut(&mut self) -> &mut bevy::prelude::World {
            unsafe { &mut *self.world }
        }
        pub fn state(&self) -> &super::WaylandState {
            unsafe { &*self.state }
        }
    }
}

pub struct WorldDispatch {
    erased: erased::ErasedStuff,
}

impl WorldDispatch {
    unsafe fn new(state: *mut WaylandState, world: *mut bevy::prelude::World) -> Self {
        Self {
            erased: unsafe { erased::ErasedStuff::new(state, world) },
        }
    }

    fn state_mut(&mut self) -> &mut WaylandState {
        self.erased.state_mut()
    }

    fn world_mut(&mut self) -> &mut bevy::prelude::World {
        self.erased.world_mut()
    }

    fn state(&self) -> &WaylandState {
        self.erased.state()
    }
}
