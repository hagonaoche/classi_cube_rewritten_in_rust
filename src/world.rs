// src/world.rs - Port of ClassiCube World.h & World.c
use crate::block_id::{Block, BlockID};
use crate::core::PackedCol;

pub const CHUNK_SIZE: usize = 16;
pub const CHUNK_SHIFT: usize = 4;
pub const CHUNK_MASK: usize = 15;

#[derive(Debug, Clone)]
pub struct WorldEnv {
    pub sky_col: PackedCol,
    pub fog_col: PackedCol,
    pub clouds_col: PackedCol,
    pub sun_col: PackedCol,
    pub shadow_col: PackedCol,
    pub edge_block: BlockID,
    pub sides_block: BlockID,
    pub edge_height: i32,
    pub clouds_height: i32,
}

impl Default for WorldEnv {
    fn default() -> Self {
        Self {
            sky_col: PackedCol::make(153, 204, 255, 255),
            fog_col: PackedCol::make(255, 255, 255, 255),
            clouds_col: PackedCol::make(255, 255, 255, 255),
            sun_col: PackedCol::make(255, 255, 255, 255),
            shadow_col: PackedCol::make(155, 155, 155, 255),
            edge_block: Block::StillWater.id(),
            sides_block: Block::Bedrock.id(),
            edge_height: -1,
            clouds_height: -1,
        }
    }
}

pub struct World {
    pub width: i32,
    pub height: i32,
    pub length: i32,
    pub blocks: Vec<BlockID>,
    pub env: WorldEnv,
}

impl World {
    pub fn new(width: i32, height: i32, length: i32) -> Self {
        let total = (width as usize) * (height as usize) * (length as usize);
        let mut env = WorldEnv::default();
        env.edge_height = height / 2;
        env.clouds_height = height + 2;

        Self {
            width,
            height,
            length,
            blocks: vec![Block::Air.id(); total],
            env,
        }
    }

    #[inline]
    pub fn contains(&self, x: i32, y: i32, z: i32) -> bool {
        x >= 0 && y >= 0 && z >= 0 && x < self.width && y < self.height && z < self.length
    }

    #[inline]
    pub fn pack_index(&self, x: i32, y: i32, z: i32) -> usize {
        ((y * self.length + z) * self.width + x) as usize
    }

    pub fn get_block(&self, x: i32, y: i32, z: i32) -> BlockID {
        if !self.contains(x, y, z) {
            return Block::Air.id();
        }
        self.blocks[self.pack_index(x, y, z)]
    }

    pub fn set_block(&mut self, x: i32, y: i32, z: i32, block: BlockID) -> bool {
        if !self.contains(x, y, z) {
            return false;
        }
        let idx = self.pack_index(x, y, z);
        self.blocks[idx] = block;
        true
    }

    /// Generates a simple flat grass/dirt/stone test world
    pub fn generate_flat(&mut self) {
        let ground_y = self.height / 2;
        for y in 0..=ground_y {
            let block = if y == ground_y {
                Block::Grass.id()
            } else if y >= ground_y - 3 {
                Block::Dirt.id()
            } else {
                Block::Stone.id()
            };

            for z in 0..self.length {
                for x in 0..self.width {
                    self.set_block(x, y, z, block);
                }
            }
        }
    }
}
