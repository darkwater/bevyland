mod utils;
mod wayland;

use std::error::Error;

use bevy::{
    log::LogPlugin,
    prelude::*,
    window::{PresentMode, WindowResolution},
    winit::WinitSettings,
};
use bevy_egui::{EguiContexts, EguiPrimaryContextPass};
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

use crate::{
    utils::Comp,
    wayland::{WaylandPlugin, WaylandResource},
};

fn main() -> Result<(), Box<dyn Error>> {
    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.035, 0.045, 0.070)))
        .insert_resource(WinitSettings::continuous())
        .add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "bevyland".into(),
                        resolution: WindowResolution::new(1920, 1080),
                        present_mode: PresentMode::AutoVsync,
                        ..default()
                    }),
                    ..default()
                })
                .set(LogPlugin {
                    filter: String::from("bevyland=debug,") + &LogPlugin::default().filter,
                    ..LogPlugin::default()
                }),
            EguiPlugin::default(),
            WorldInspectorPlugin::default(),
            WaylandPlugin,
        ))
        .add_systems(Startup, setup_scene)
        .add_systems(EguiPrimaryContextPass, ui_example_system)
        .add_systems(Update, reap_children);

    app.run();
    Ok(())
}

fn setup_scene(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn ui_example_system(
    mut contexts: EguiContexts,
    wayland: Res<WaylandResource>,
    mut commands: Commands,
) -> Result {
    egui::Window::new("spawner").show(contexts.ctx_mut()?, |ui| {
        for cmd in ["kitty", "wev", "weston-eventdemo", "weston-flower", "weston-simple-shm"] {
            if ui.button(cmd).clicked() {
                commands.spawn((
                    Comp(
                        std::process::Command::new("sh")
                            .arg("-c")
                            .arg(cmd)
                            .env("WAYLAND_DISPLAY", wayland.listener.socket_name().unwrap())
                            .spawn()
                            .expect("failed to spawn kitty"),
                    ),
                    Name::new(cmd),
                ));
            }
        }
    });

    Ok(())
}

fn reap_children(
    mut query: Query<(Entity, &mut Comp<std::process::Child>)>,
    mut commands: Commands,
) {
    for (entity, mut child) in query.iter_mut() {
        if let Some(status) = child.0.try_wait().expect("failed to wait on child") {
            info!("Child exited with status: {:?}", status);
            commands.entity(entity).despawn();
        }
    }
}
