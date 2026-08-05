use bevy::prelude::*;
use smithay::{
    delegate_shm,
    reexports::wayland_server::protocol::wl_buffer::WlBuffer,
    wayland::{
        buffer::BufferHandler,
        shm::{ShmHandler, ShmState},
    },
};

use crate::wayland::WorldDispatch;

impl ShmHandler for WorldDispatch {
    fn shm_state(&self) -> &ShmState {
        &self.state().shm
    }
}

impl BufferHandler for WorldDispatch {
    fn buffer_destroyed(&mut self, buffer: &WlBuffer) {
        debug!("Buffer destroyed: {:?}", buffer);
    }
}

delegate_shm!(WorldDispatch);
