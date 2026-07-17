use image::ImageReader;
use std::io::Cursor;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum BlockType {
    Air = 0,
    Grass = 1,
    Dirt = 2,
    Stone = 3,
} // spawn(BlockType::Air

#[derive(Copy, Clone, Debug)]
pub struct BlockState {
    pub block_type: BlockType,
    pub current_anim_frame: u8,
}

pub struct BlockProperties {
    pub rigidbody: bool,
    pub block_type: BlockType,

    pub top_texture: Option<&'static [u8]>,
    pub left_texture: Option<&'static [u8]>,
    pub right_texture: Option<&'static [u8]>,

    pub breaking_animation: Vec<Box<[u32]>>,
    pub step_sound_id: u8,
}

pub fn create_base_registry() -> Vec<BlockProperties> {
    vec![
        // Air
        BlockProperties {
            rigidbody: false,
            block_type: BlockType::Air,
            top_texture: None,
            left_texture: None,
            right_texture: None,
            breaking_animation: Vec::new(),
            step_sound_id: 0,
        },
        // Grass Block
        BlockProperties {
            rigidbody: true,
            block_type: BlockType::Grass,
            top_texture: Some(include_bytes!("blocks/grass/grass_top.png")),
            left_texture: Some(include_bytes!("blocks/grass/grass_left.png")),
            right_texture: Some(include_bytes!("blocks/grass/grass_right.png")),
            breaking_animation: Vec::new(),
            step_sound_id: 1,
        },
    ]
}

pub fn load_png_to_buffer(bytes: &[u8], width: usize, height: usize) -> Box<[u32]> {
    // Decode the raw compressed PNG bytes into an RGBA image array
    let img = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .expect("Failed to guess image format")
        .decode()
        .expect("Failed to decode image")
        .to_rgba8();

    // Create our flat destination buffer filled with zeros
    let mut buffer = vec![0; width * height];

    // Loop through every pixel in the decoded PNG image
    for (i, pixel) in img.pixels().enumerate() {
        if i >= buffer.len() {
            break;
        }

        let r = pixel[0] as u32;
        let g = pixel[1] as u32;
        let b = pixel[2] as u32;
        let a = pixel[3] as u32;

        buffer[i] = (a << 24) | (r << 16) | (g << 8) | b
    }

    buffer.into_boxed_slice()
}

// loops to draw the 3 faces of a block

pub fn draw_top_face(
    screen_buffer: &mut [u32],
    screen_width: usize,
    bx: i32,
    by: i32,
    texture: &[u32],
) {
    let screen_height = screen_buffer.len() / screen_width;
    for ty in 0..16 {
        for tx in 0..32 {
            let px = bx + tx as i32;
            let py = by + ty as i32;
            if px >= 0 && px < screen_width as i32 && py >= 0 && py < screen_height as i32 {
                let pixel_color = texture[tx + (ty * 32)];
                if pixel_color != 0x00000000 {
                    let index = px as usize + (py as usize * screen_width);
                    screen_buffer[index] = pixel_color;
                }
            }
        }
    }
}

pub fn draw_left_face(
    screen_buffer: &mut [u32],
    screen_width: usize,
    bx: i32,
    by: i32,
    texture: &[u32],
) {
    let left_offset_x = 0;
    let left_offset_y = 8;
    let screen_height = screen_buffer.len() / screen_width;
    for ly in 0..23 {
        for lx in 0..16 {
            let px = bx + left_offset_x + lx as i32;
            let py = by + left_offset_y + ly as i32;
            if px >= 0 && px < screen_width as i32 && py >= 0 && py < screen_height as i32 {
                let pixel_color = texture[lx + (ly * 16)];
                if pixel_color != 0x00000000 {
                    let index = px as usize + (py as usize * screen_width);
                    screen_buffer[index] = pixel_color;
                }
            }
        }
    }
}

pub fn draw_right_face(
    screen_buffer: &mut [u32],
    screen_width: usize,
    bx: i32,
    by: i32,
    texture: &[u32],
) {
    let right_offset_x = 16;
    let right_offset_y = 8;
    let screen_height = screen_buffer.len() / screen_width;
    for ry in 0..23 {
        for rx in 0..16 {
            let px = bx + right_offset_x + rx as i32;
            let py = by + right_offset_y + ry as i32;
            if px >= 0 && px < screen_width as i32 && py >= 0 && py < screen_height as i32 {
                let pixel_color = texture[rx + (ry * 16)];
                if pixel_color != 0x00000000 {
                    let index = px as usize + (py as usize * screen_width);
                    screen_buffer[index] = pixel_color;
                }
            }
        }
    }
}

/// Checks if a face should be drawn by looking at the adjacent block's properties.
pub fn should_render_face(adjacent_block: BlockState) -> bool {
    adjacent_block.block_type == BlockType::Air
}

pub struct TextureManager {
    // Stores: BlockType -> (TopTexture, LeftTexture, RightTexture)
    pub loaded_textures: std::collections::HashMap<BlockType, (Box<[u32]>, Box<[u32]>, Box<[u32]>)>,
}

impl TextureManager {
    pub fn new() -> Self {
        Self {
            loaded_textures: std::collections::HashMap::new(),
        }
    }

    /// Loads the textures for the given block type if not already loaded.
    pub fn ensure_loaded(&mut self, block_type: BlockType, registry: &[BlockProperties]) {
        if self.loaded_textures.contains_key(&block_type) {
            return;
        }

        let props = &registry[block_type as usize];

        let top = props
            .top_texture
            .map(|bytes| load_png_to_buffer(bytes, 32, 16))
            .unwrap_or_else(|| vec![0; 32 * 16].into_boxed_slice());
        let left = props
            .left_texture
            .map(|bytes| load_png_to_buffer(bytes, 16, 23))
            .unwrap_or_else(|| vec![0; 16 * 23].into_boxed_slice());
        let right = props
            .right_texture
            .map(|bytes| load_png_to_buffer(bytes, 16, 23))
            .unwrap_or_else(|| vec![0; 16 * 23].into_boxed_slice());

        self.loaded_textures.insert(block_type, (top, left, right));
    }

    /// Unloads any textures not specified in the active set to free heap space.
    pub fn keep_only(&mut self, active_types: &std::collections::HashSet<BlockType>) {
        self.loaded_textures
            .retain(|key, _| active_types.contains(key));
    }
}
