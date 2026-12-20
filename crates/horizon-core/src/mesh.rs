use crate::{
    Block,
    Chunk,
    CHUNK_HEIGHT,
    CHUNK_WIDTH,
};

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub vertices: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    pub colors: Vec<[f32; 4]>,
}

#[derive(Debug, Clone, Default)]
pub struct ChunkMeshes {
    pub solid: Mesh,
    pub transparent: Mesh,
}

#[derive(Clone, Copy)]
struct Face {
    normal: [f32; 3],
    corners: [[f32; 3]; 4],
    shade: f32,
}

const FACES: [Face; 6] = [
    Face {
        normal: [0.0, 0.0, -1.0],
        corners: [
            [0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0, 0.0, 0.0],
        ],
        shade: 0.75,
    },
    Face {
        normal: [0.0, 0.0, 1.0],
        corners: [
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 1.0],
        ],
        shade: 0.85,
    },
    Face {
        normal: [0.0, -1.0, 0.0],
        corners: [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
        ],
        shade: 0.55,
    },
    Face {
        normal: [0.0, 1.0, 0.0],
        corners: [
            [0.0, 1.0, 0.0],
            [0.0, 1.0, 1.0],
            [1.0, 1.0, 1.0],
            [1.0, 1.0, 0.0],
        ],
        shade: 1.0,
    },
    Face {
        normal: [-1.0, 0.0, 0.0],
        corners: [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 1.0],
            [0.0, 1.0, 0.0],
        ],
        shade: 0.8,
    },
    Face {
        normal: [1.0, 0.0, 0.0],
        corners: [
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0, 1.0, 1.0],
            [1.0, 0.0, 1.0],
        ],
        shade: 0.9,
    },
];

fn is_air(block: Option<Block>) -> bool {
    block == None || block == Some(Block::Air)
}

fn is_transparent(block: Block) -> bool {
    matches!(
        block,
        Block::Water
            | Block::Leaves
            | Block::SnowyLeaves
            | Block::TallGrass
            | Block::Flower
    )
}

fn block_color(block: Block) -> [f32; 3] {
    match block {
        Block::Grass => [0.35, 0.72, 0.24],
        Block::Dirt => [0.48, 0.30, 0.17],
        Block::Stone => [0.48, 0.49, 0.51],
        Block::Water => [0.12, 0.38, 0.85],
        Block::Sand => [0.86, 0.78, 0.52],
        Block::Snow => [0.92, 0.96, 1.0],
        Block::Log => [0.42, 0.25, 0.12],
        Block::Leaves => [0.16, 0.48, 0.17],
        Block::SnowyLeaves => [0.65, 0.83, 0.92],
        Block::Cactus => [0.12, 0.52, 0.19],
        Block::TallGrass => [0.22, 0.68, 0.19],
        Block::Flower => [0.95, 0.25, 0.42],
        Block::Air => [0.0, 0.0, 0.0],
    }
}

fn neighbor_block(
    chunk: &Chunk,
    x: usize,
    y: usize,
    z: usize,
    face: usize,
) -> Option<Block> {
    match face {
        0 if z > 0 =>
            chunk.get(x, y, z - 1),

        1 if z + 1 < CHUNK_WIDTH =>
            chunk.get(x, y, z + 1),

        2 if y > 0 =>
            chunk.get(x, y - 1, z),

        3 if y + 1 < CHUNK_HEIGHT =>
            chunk.get(x, y + 1, z),

        4 if x > 0 =>
            chunk.get(x - 1, y, z),

        5 if x + 1 < CHUNK_WIDTH =>
            chunk.get(x + 1, y, z),

        _ => None,
    }
}

fn should_render_face(
    current: Block,
    neighbor: Option<Block>,
) -> bool {
    match neighbor {
        None => true,

        Some(Block::Air) => true,

        Some(other) if other == current => false,

        Some(other) => {
            !is_transparent(other)
                && is_transparent(current)
        }
    }
}

fn add_face(
    mesh: &mut Mesh,
    face: Face,
    x: usize,
    y: usize,
    z: usize,
    color: [f32; 3],
) {
    let base = mesh.vertices.len() as u32;

    for corner in face.corners {
        mesh.vertices.push([
            x as f32 + corner[0],
            y as f32 + corner[1],
            z as f32 + corner[2],
        ]);

        mesh.colors.push([
            color[0] * face.shade,
            color[1] * face.shade,
            color[2] * face.shade,
            1.0,
        ]);
    }

    mesh.indices.extend_from_slice(&[
        base,
        base + 1,
        base + 2,
        base,
        base + 2,
        base + 3,
    ]);
}

// ==========================================
// CHUNK MESH GENERATION
// ==========================================

pub fn generate_chunk_meshes(
    chunk: &Chunk,
) -> ChunkMeshes {
    let mut meshes = ChunkMeshes::default();

    for x in 0..CHUNK_WIDTH {
        for y in 0..CHUNK_HEIGHT {
            for z in 0..CHUNK_WIDTH {
                let Some(block) = chunk.get(x, y, z) else {
                    continue;
                };

                if block == Block::Air {
                    continue;
                }

                let transparent = is_transparent(block);

                let color = block_color(block);

                let target_mesh = if transparent {
                    &mut meshes.transparent
                } else {
                    &mut meshes.solid
                };

                for (face_index, face) in
                    FACES.iter().enumerate()
                {
                    let neighbor = neighbor_block(
                        chunk,
                        x,
                        y,
                        z,
                        face_index,
                    );

                    if should_render_face(block, neighbor) {
                        add_face(
                            target_mesh,
                            *face,
                            x,
                            y,
                            z,
                            color,
                        );
                    }
                }
            }
        }
    }

    meshes
}

// ==========================================
// SINGLE CUBE MESH
// ==========================================

pub fn cube_mesh() -> Mesh {
    let mut mesh = Mesh::default();

    for face in FACES {
        add_face(
            &mut mesh,
            face,
            0,
            0,
            0,
            [1.0, 1.0, 1.0],
        );
    }

    mesh
}

// ==========================================
// TESTS
// ==========================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cube_has_twenty_four_vertices() {
        let mesh = cube_mesh();

        assert_eq!(mesh.vertices.len(), 24);
    }

    #[test]
    fn cube_has_thirty_six_indices() {
        let mesh = cube_mesh();

        assert_eq!(mesh.indices.len(), 36);
    }

    #[test]
    fn cube_has_matching_colors() {
        let mesh = cube_mesh();

        assert_eq!(
            mesh.vertices.len(),
            mesh.colors.len()
        );
    }

    #[test]
    fn empty_chunk_has_empty_mesh() {
        let chunk = Chunk::new();

        let meshes = generate_chunk_meshes(&chunk);

        assert!(meshes.solid.vertices.is_empty());
        assert!(meshes.transparent.vertices.is_empty());
    }

    #[test]
    fn single_block_generates_six_faces() {
        let mut chunk = Chunk::new();

        chunk.set(0, 0, 0, Block::Stone);

        let meshes = generate_chunk_meshes(&chunk);

        assert_eq!(meshes.solid.vertices.len(), 24);
        assert_eq!(meshes.solid.indices.len(), 36);
    }

    #[test]
    fn adjacent_blocks_hide_internal_faces() {
        let mut chunk = Chunk::new();

        chunk.set(0, 0, 0, Block::Stone);
        chunk.set(1, 0, 0, Block::Stone);

        let meshes = generate_chunk_meshes(&chunk);

        // Two cubes share one face.
        // Ten visible faces remain.
        assert_eq!(meshes.solid.vertices.len(), 40);
        assert_eq!(meshes.solid.indices.len(), 60);
    }

    #[test]
    fn water_uses_transparent_mesh() {
        let mut chunk = Chunk::new();

        chunk.set(0, 0, 0, Block::Water);

        let meshes = generate_chunk_meshes(&chunk);

        assert!(meshes.solid.vertices.is_empty());
        assert_eq!(meshes.transparent.vertices.len(), 24);
    }

    #[test]
    fn generated_mesh_has_valid_indices() {
        let mut chunk = Chunk::new();

        chunk.set(0, 0, 0, Block::Stone);
        chunk.set(1, 0, 0, Block::Dirt);

        let meshes = generate_chunk_meshes(&chunk);

        for index in &meshes.solid.indices {
            assert!((*index as usize) < meshes.solid.vertices.len());
        }
    }
}