use crate::block_id::{Block, BlockID};
use crate::core::PackedCol;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollideType {
    Gas = 0,
    Liquid = 1,
    Solid = 2,
    Ice = 3,
    SlipperyIce = 4,
    LiquidWater = 5,
    LiquidLava = 6,
    ClimbRope = 7,
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawType {
    Opaque = 0,
    Transparent = 1,
    TransparentThick = 2,
    Translucent = 3,
    Gas = 4,
    Sprite = 5,
}

#[derive(Debug, Clone, Copy)]
pub struct BlockProps {
    pub collide: CollideType,
    pub extended_collide: CollideType,
    pub draw: DrawType,
    pub blocks_light: bool,
    pub full_bright: bool,
    pub textures: [u16; 6], // Top, Bottom, Front, Back, Left, Right
    pub min_bb: [f32; 3],
    pub max_bb: [f32; 3],
    pub fog_col: PackedCol,
    pub fog_density: f32,
    pub speed_multiplier: f32,
}

impl Default for BlockProps {
    fn default() -> Self {
        Self {
            collide: CollideType::Solid,
            extended_collide: CollideType::Solid,
            draw: DrawType::Opaque,
            blocks_light: true,
            full_bright: false,
            textures: [1; 6],
            min_bb: [0.0, 0.0, 0.0],
            max_bb: [1.0, 1.0, 1.0],
            fog_col: PackedCol::make(0, 0, 0, 0),
            fog_density: 0.0,
            speed_multiplier: 1.0,
        }
    }
}

pub struct BlockRegistry {
    pub props: Vec<BlockProps>,
}

impl BlockRegistry {
    pub fn new() -> Self {
        let mut props = vec![BlockProps::default(); Block::MAX_DEFINED];

        // Air
        props[Block::Air.id() as usize] = BlockProps {
            collide: CollideType::Gas,
            extended_collide: CollideType::Gas,
            draw: DrawType::Gas,
            blocks_light: false,
            textures: [0; 6],
            ..Default::default()
        };

        // Stone
        props[Block::Stone.id() as usize].textures = [1; 6];

        // Grass (Top=0, Bottom=2, Sides=3)
        props[Block::Grass.id() as usize].textures = [0, 2, 3, 3, 3, 3];

        // Dirt
        props[Block::Dirt.id() as usize].textures = [2; 6];

        // Water
        props[Block::Water.id() as usize] = BlockProps {
            collide: CollideType::LiquidWater,
            extended_collide: CollideType::LiquidWater,
            draw: DrawType::Translucent,
            blocks_light: false,
            textures: [14; 6],
            fog_col: PackedCol::make(5, 5, 51, 255),
            fog_density: 0.1,
            speed_multiplier: 0.5,
            ..Default::default()
        };

        // Lava
        props[Block::Lava.id() as usize] = BlockProps {
            collide: CollideType::LiquidLava,
            extended_collide: CollideType::LiquidLava,
            draw: DrawType::Opaque,
            blocks_light: true,
            full_bright: true,
            textures: [30; 6],
            fog_col: PackedCol::make(153, 25, 0, 255),
            fog_density: 1.8,
            speed_multiplier: 0.5,
            ..Default::default()
        };

        // Glass
        props[Block::Glass.id() as usize] = BlockProps {
            draw: DrawType::Transparent,
            blocks_light: false,
            textures: [49; 6],
            ..Default::default()
        };

        // Custom Modded Block 66: RubyBlock
        props[Block::RubyBlock.id() as usize] = BlockProps {
            collide: CollideType::Solid,
            draw: DrawType::Opaque,
            blocks_light: true,
            full_bright: true,
            textures: [55; 6],
            ..Default::default()
        };

        // Custom Modded Block 67: NeonGlass
        props[Block::NeonGlass.id() as usize] = BlockProps {
            collide: CollideType::Solid,
            draw: DrawType::Translucent,
            blocks_light: false,
            full_bright: true,
            textures: [56; 6],
            ..Default::default()
        };

        Self { props }
    }

    pub fn get(&self, id: BlockID) -> &BlockProps {
        self.props.get(id as usize).unwrap_or(&self.props[0])
    }
}
