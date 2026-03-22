use glam::{Vec3, Quat};
use hecs::{World, Entity};

pub struct Transform {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }
}

pub struct MeshComponent {
    pub vertex_buffer_id: u32,
    pub index_buffer_id: u32,
    pub num_indices: u32,
}

pub struct Scene {
    pub world: World,
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}

impl Scene {
    pub fn new() -> Self {
        Self {
            world: World::new(),
        }
    }

    pub fn spawn_entity(&mut self, transform: Transform, mesh: Option<MeshComponent>) -> Entity {
        if let Some(m) = mesh {
            self.world.spawn((transform, m))
        } else {
            self.world.spawn((transform,))
        }
    }
}
