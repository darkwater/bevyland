use bevy::prelude::*;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;

use super::WorldDispatch;
use crate::utils::Comp;

impl WorldDispatch {
    pub fn surface_entity(&mut self, surface: &WlSurface) -> Option<Entity> {
        self.world_mut()
            .query::<(Entity, &Comp<WlSurface>)>()
            .iter(self.world_mut())
            .find(|(_, comp)| comp.0 == *surface)
            .map(|(entity, _)| entity)
    }
}
