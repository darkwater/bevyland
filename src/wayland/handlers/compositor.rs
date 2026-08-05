use bevy::{
    image::{CompressedImageFormats, ImageType},
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
    },
};
use smithay::{
    backend::renderer::utils::on_commit_buffer_handler,
    delegate_compositor,
    reexports::wayland_server::{
        Client,
        backend::{ClientData, ClientId, DisconnectReason},
        protocol::{wl_buffer::WlBuffer, wl_shm, wl_surface::WlSurface},
    },
    wayland::{
        compositor::{
            BufferAssignment, CompositorClientState, CompositorHandler, CompositorState,
            SurfaceAttributes,
        },
        shm::with_buffer_contents,
    },
};

use crate::{
    utils::Comp,
    wayland::{WaylandClientState, WorldDispatch},
};

impl CompositorHandler for WorldDispatch {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.state_mut().compositor
    }

    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        &client
            .get_data::<WaylandClientState>()
            .expect("all clients are initialized with WaylandClientState")
            .compositor_state
    }

    fn commit(&mut self, surface: &WlSurface) {
        on_commit_buffer_handler::<Self>(surface);

        let new_buffer: Option<WlBuffer> =
            smithay::wayland::compositor::with_states(surface, |states| {
                let mut cached = states.cached_state.get::<SurfaceAttributes>();
                let attributes = cached.current();

                match attributes.buffer.as_ref() {
                    Some(BufferAssignment::NewBuffer(buffer)) => Some(buffer.clone()),
                    _ => None,
                }
            });

        if let Some(buffer) = new_buffer {
            with_buffer_contents(&buffer, |ptr, len, data| {
                let entity = self
                    .surface_entity(surface)
                    .expect("surface entity should exist");

                debug!("Buffer contents: ptr={:?}, len={:?}, data={:?}", ptr, len, data);

                let texture_descriptor = TextureDescriptor {
                    label: None,
                    size: Extent3d {
                        width: data.width as u32,
                        height: data.height as u32,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format: match data.format {
                        wl_shm::Format::Argb8888 => TextureFormat::Rgba8Unorm,
                        wl_shm::Format::Xrgb8888 => TextureFormat::Rgba8Unorm,
                        _ => panic!("Unsupported format: {:?}", data.format),
                    },
                    usage: TextureUsages::COPY_SRC
                        | TextureUsages::COPY_DST
                        | TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                };

                debug!("Expected image size: {:?}", texture_descriptor);

                let image = Image {
                    data: Some(Vec::from(unsafe { core::slice::from_raw_parts(ptr, len) })),
                    texture_descriptor,
                    ..Image::default()
                };

                debug!("Image size: {:?}", image.size());

                let image = self.world_mut().add_asset(image);

                self.world_mut()
                    .entity_mut(entity)
                    .insert(Sprite::from_image(image));
            })
            .expect("failed to read buffer contents");
        }
    }

    fn new_surface(&mut self, surface: &WlSurface) {
        self.world_mut().spawn((
            Comp(surface.clone()),
            Transform::default(),
            Visibility::default(),
        ));
    }

    fn new_subsurface(&mut self, surface: &WlSurface, parent: &WlSurface) {
        let parent = self.surface_entity(parent);
        let child = self.surface_entity(surface);

        if let (Some(parent), Some(child)) = (parent, child) {
            self.world_mut().entity_mut(parent).add_child(child);
        } else {
            error!(
                "Failed to find parent or child surface for subsurface: {surface:?}, {parent:?}"
            );
        }
    }

    fn destroyed(&mut self, surface: &WlSurface) {
        if let Some(entity) = self.surface_entity(surface) {
            // TODO: check children?
            self.world_mut().despawn(entity);
        } else {
            error!("Failed to find entity for destroyed surface: {surface:?}");
        }
    }
}

impl ClientData for WaylandClientState {
    fn initialized(&self, client_id: ClientId) {
        debug!("Wayland client initialized: {client_id:?}");
    }

    fn disconnected(&self, client_id: ClientId, reason: DisconnectReason) {
        debug!("Wayland client disconnected: {client_id:?} ({reason:?})");
    }
}

delegate_compositor!(WorldDispatch);
