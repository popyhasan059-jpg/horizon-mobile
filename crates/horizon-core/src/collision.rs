use std::collections::HashMap;

use glam::Vec3;

use crate::{Block, Chunk, ChunkPosition, CHUNK_WIDTH};

/// Read-only access to loaded voxel chunks for collision checks.
pub struct CollisionWorld<'a> {
    pub chunks: &'a HashMap<ChunkPosition, Chunk>,
}

impl<'a> CollisionWorld<'a> {
    pub fn new(chunks: &'a HashMap<ChunkPosition, Chunk>) -> Self {
        Self { chunks }
    }

    /// Returns true when a world-space block coordinate is solid.
    pub fn is_solid_at(&self, x: i32, y: i32, z: i32) -> bool {
        if y < 0 {
            return true;
        }

        let chunk_x = x.div_euclid(CHUNK_WIDTH as i32);
        let chunk_z = z.div_euclid(CHUNK_WIDTH as i32);

        let local_x = x.rem_euclid(CHUNK_WIDTH as i32) as usize;
        let local_z = z.rem_euclid(CHUNK_WIDTH as i32) as usize;

        let position = ChunkPosition::new(chunk_x, chunk_z);

        let Some(chunk) = self.chunks.get(&position) else {
            return false;
        };

        let Some(block) = chunk.get(local_x, y as usize, local_z) else {
            return false;
        };

        !matches!(
            block,
            Block::Air
                | Block::Water
                | Block::TallGrass
                | Block::Flower
        )
    }

    /// Tests whether an axis-aligned player box overlaps solid blocks.
    pub fn collides_aabb(
        &self,
        min: Vec3,
        max: Vec3,
    ) -> bool {
        let epsilon = 0.0001;

        let min_x = min.x.floor() as i32;
        let min_y = min.y.floor() as i32;
        let min_z = min.z.floor() as i32;

        let max_x = (max.x - epsilon).floor() as i32;
        let max_y = (max.y - epsilon).floor() as i32;
        let max_z = (max.z - epsilon).floor() as i32;

        for x in min_x..=max_x {
            for y in min_y..=max_y {
                for z in min_z..=max_z {
                    if self.is_solid_at(x, y, z) {
                        return true;
                    }
                }
            }
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_solid_block() {
        let mut chunk = Chunk::new();
        chunk.set(2, 4, 3, Block::Stone);

        let mut chunks = HashMap::new();
        chunks.insert(ChunkPosition::new(0, 0), chunk);

        let world = CollisionWorld::new(&chunks);

        assert!(world.is_solid_at(2, 4, 3));
        assert!(!world.is_solid_at(2, 5, 3));
    }

    #[test]
    fn air_and_water_are_not_solid() {
        let mut chunk = Chunk::new();
        chunk.set(1, 2, 1, Block::Water);

        let mut chunks = HashMap::new();
        chunks.insert(ChunkPosition::new(0, 0), chunk);

        let world = CollisionWorld::new(&chunks);

        assert!(!world.is_solid_at(0, 0, 0));
        assert!(!world.is_solid_at(1, 2, 1));
    }

    #[test]
    fn detects_collision_with_player_box() {
        let mut chunk = Chunk::new();
        chunk.set(2, 3, 2, Block::Stone);

        let mut chunks = HashMap::new();
        chunks.insert(ChunkPosition::new(0, 0), chunk);

        let world = CollisionWorld::new(&chunks);

        assert!(world.collides_aabb(
            Vec3::new(2.1, 3.1, 2.1),
            Vec3::new(2.9, 3.9, 2.9),
        ));

        assert!(!world.collides_aabb(
            Vec3::new(4.1, 3.1, 4.1),
            Vec3::new(4.9, 3.9, 4.9),
        ));
    }

    #[test]
    fn supports_negative_world_coordinates() {
        let mut chunk = Chunk::new();
        chunk.set(15, 4, 15, Block::Stone);

        let mut chunks = HashMap::new();
        chunks.insert(ChunkPosition::new(-1, -1), chunk);

        let world = CollisionWorld::new(&chunks);

        assert!(world.is_solid_at(-1, 4, -1));
    }

    #[test]
    fn blocks_below_world_are_solid() {
        let chunks = HashMap::new();
        let world = CollisionWorld::new(&chunks);

        assert!(world.is_solid_at(0, -1, 0));
    }
}