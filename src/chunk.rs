use crate::block::{BlockState, BlockType};
use std::collections::HashSet;

// Dimensions of a chunk (16, 16, 128)
pub const CHUNK_X: usize = 16; // x, east and west
pub const CHUNK_Y: usize = 128; // y, up and down 
pub const CHUNK_Z: usize = 16; // z, north and south


pub const TOTAL_BLOCKS: usize = CHUNK_X * CHUNK_Z * CHUNK_Y;

pub const WORLD_ORIGIN_Y: usize = 64; // local index 64 represents World Y = 0

pub const SEA_LEVEL: usize = WORLD_ORIGIN_Y; // Y: 0 (local: 64)

pub const MIN_MOUNTAIN_HEIGHT: usize = WORLD_ORIGIN_Y + 1; // Y: +1 (local: 65)
pub const MAX_MOUNTAIN_HEIGHT: usize = WORLD_ORIGIN_Y + 46; // Y: +46 (local: 110)


pub const MIN_CAVE_DEPTH: usize = WORLD_ORIGIN_Y - 60; // Y: -60 (local: 4)
pub const MAX_CAVE_DEPTH: usize = WORLD_ORIGIN_Y - 10; // Y: -10 (local: 54)

pub const BEDROCK_LEVEL: usize = WORLD_ORIGIN_Y - 64; // Y: -64 (local: 0)

pub struct Chunk {

    pub blocks: [BlockState; TOTAL_BLOCKS],
}

impl Chunk {
    /// Creates a completely new chunk filled entirely with Air blocks
    pub fn new() -> Self {
        let default_state = BlockState {
            block_type: BlockType::Air,
            current_anim_frame: 0,
        };

        Chunk {
            blocks: [default_state; TOTAL_BLOCKS],
        }
    }

    pub fn get_block_index(&self, x: i32, z: i32, y: i32) -> Option<usize> {
    
        if x >= 0 && x < (CHUNK_X as i32) &&
           z >= 0 && z < (CHUNK_Z as i32) &&
           y >= 0 && y < (CHUNK_Y as i32) 
        {
            let ux = x as usize;
            let uz = z as usize;
            let uy = y as usize;

            let index = ux + (uz * CHUNK_X) + (uy * CHUNK_X * CHUNK_Z);
                
            Some(index)
        } else {
            None // Safely caught out-of-bounds coordinates!
        }

    }

    /// Returns a set of all unique block types currently present in this chunk.
    pub fn get_unique_block_types(&self) -> HashSet<BlockType> {
        let mut unique_types = HashSet::new();
        for block in self.blocks.iter() {
            if block.block_type != BlockType::Air {
                unique_types.insert(block.block_type);
            }
        }
        unique_types
    }

    /// Renders the chunk, culling faces that are covered by adjacent blocks.
    pub fn render(&self, screen_buffer: &mut [u32], screen_width: usize, texture_manager: &crate::block::TextureManager, chunk_world_x: i32, chunk_world_y: i32) {
        let start_x = chunk_world_x;
        let start_y = chunk_world_y;

        // Loop through all blocks in Y-Z-X order for optimal CPU cache usage
        for y in 0..CHUNK_Y {
            for z in 0..CHUNK_Z {
                for x in 0..CHUNK_X {
                    // Find the index of the current block in the flat array
                    let current_index = match self.get_block_index(x as i32, z as i32, y as i32) {
                        Some(idx) => idx,
                        None => continue,
                    };

                    // Get the block state and skip rendering if it is Air
                    let current_block = self.blocks[current_index];
                    if current_block.block_type == BlockType::Air {
                        continue;
                    }

                    // Retrieve the preloaded textures from the dynamic manager
                    let (top_texture, left_texture, right_texture) = match texture_manager.loaded_textures.get(&current_block.block_type) {
                        Some(textures) => textures,
                        None => continue, // Skip drawing if texture isn't loaded
                    };

                    // Calculate 2.5D isometric projection screen coordinates
                    let bx = start_x + (x as i32 * 16) - (z as i32 * 16);
                    let by = start_y + (x as i32 * 8) + (z as i32 * 8) - (y as i32 * 15);

                    // 1. Check neighbor in +Y direction (above) for top face culling
                    let draw_top = if y + 1 < CHUNK_Y {
                        if let Some(above_idx) = self.get_block_index(x as i32, z as i32, (y + 1) as i32) {
                            crate::block::should_render_face(self.blocks[above_idx])
                        } else {
                            true
                        }
                    } else {
                        true
                    };

                    // Draw the top face if the neighbor is transparent or air
                    if draw_top {
                        crate::block::draw_top_face(screen_buffer, screen_width, bx, by, top_texture);
                    }

                    // 2. Check neighbor in -X direction (left) for left face culling
                    let draw_left = if x > 0 {
                        if let Some(left_idx) = self.get_block_index((x - 1) as i32, z as i32, y as i32) {
                            crate::block::should_render_face(self.blocks[left_idx])
                        } else {
                            true
                        }
                    } else {
                        true
                    };

                    // Draw the left face if the neighbor is transparent or air
                    if draw_left {
                        crate::block::draw_left_face(screen_buffer, screen_width, bx, by, left_texture);
                    }

                    // 3. Check neighbor in +X direction (right) for right face culling
                    let draw_right = if x + 1 < CHUNK_X {
                        if let Some(right_idx) = self.get_block_index((x + 1) as i32, z as i32, y as i32) {
                            crate::block::should_render_face(self.blocks[right_idx])
                        } else {
                            true
                        }
                    } else {
                        true
                    };

                    // Draw the right face if the neighbor is transparent or air
                    if draw_right {
                        crate::block::draw_right_face(screen_buffer, screen_width, bx, by, right_texture);
                    }
                }
            }
        }
    }
}
