use bevy::prelude::*;

#[derive(Resource, Deref, DerefMut)]
pub struct Singleton<T>(pub T);

#[derive(Component, Deref, DerefMut)]
pub struct Comp<T>(pub T);
