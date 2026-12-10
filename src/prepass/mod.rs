use bevy_ecs::prelude::*;
use bevy_reflect::prelude::*;
use bevy_render::{RenderApp, extract_component::ExtractComponent};

pub mod draw;
pub mod pipeline;
pub mod plugin;
pub mod queue;

#[derive(Component, Debug, Clone, Reflect, ExtractComponent)]
#[extract_app(RenderApp)]
#[reflect(Component, Debug)]
pub struct CullComputeCamera;

pub mod prelude {
    pub use crate::prepass::plugin::*;
}
