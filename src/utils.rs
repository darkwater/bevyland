use bevy::prelude::*;

#[derive(Component, Deref, DerefMut, Reflect)]
#[reflect(Component)]
pub struct Comp<T>(pub T);

#[derive(Resource, Deref, DerefMut, Reflect)]
#[reflect(Resource)]
pub struct Singleton<T>(pub T);
