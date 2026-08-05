use bevy::prelude::*;
use smithay::{
    delegate_xdg_shell,
    reexports::wayland_server::protocol::wl_seat::WlSeat,
    utils::Serial,
    wayland::shell::xdg::{
        PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
    },
};

use crate::{utils::Comp, wayland::WorldDispatch};

impl XdgShellHandler for WorldDispatch {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.state_mut().xdg_shell
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        self.world_mut().spawn(Comp(surface));
    }

    fn new_popup(&mut self, surface: PopupSurface, positioner: PositionerState) {
        todo!()
    }

    fn grab(&mut self, surface: PopupSurface, seat: WlSeat, serial: Serial) {
        todo!()
    }

    fn reposition_request(
        &mut self,
        surface: PopupSurface,
        positioner: PositionerState,
        token: u32,
    ) {
        todo!()
    }
}

delegate_xdg_shell!(WorldDispatch);
