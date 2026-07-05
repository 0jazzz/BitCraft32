use minifb::{Key, Window, WindowOptions};
use std::time::Duration;
use cap::Cap;
use std::alloc::System;


mod block;
mod chunk;
mod world;
mod biome;
mod player;
use crate::block::create_base_registry;

#[global_allocator]
static ALLOCATOR: Cap<System> = Cap::new(System, usize::MAX);

const WIDTH: usize = 320;
const HEIGHT: usize = 320;


fn main() {
    let registry = create_base_registry();

    // Create a new chunk and fill it with Grass blocks up to sea level (Y=64)
    let mut test_chunk = chunk::Chunk::new();
    for y in 0..64 {
        for z in 0..16 {
            for x in 0..16 {
                if let Some(idx) = test_chunk.get_block_index(x, z, y) {
                    test_chunk.blocks[idx] = block::BlockState {
                        block_type: block::BlockType::Grass,
                        current_anim_frame: 0,
                    };
                }
            }
        }
    }

    // Initialize the texture manager and load textures for active blocks in the chunk
    let mut texture_manager = block::TextureManager::new();
    for b_type in test_chunk.get_unique_block_types() {
        texture_manager.ensure_loaded(b_type, &registry);
    }

    // Load and decode the player's 64x64 sprite PNG
    let player_texture = block::load_png_to_buffer(include_bytes!("player/player.png"), 64, 64);

    // Instantiate player at top of the chunk (center of X/Z grid, on top of Y=64 grass)
    let mut player = player::Player::new(8.0, 64.0, 8.0);

    let mut buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];

    let mut window = Window::new(
        "BitCraft32",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )
    .unwrap_or_else(|e| {
        panic!("{}", e);
    });

    // Limit to max ~60 fps update rate
    window.limit_update_rate(Some(Duration::from_micros(16600)));

    while window.is_open() && !window.is_key_down(Key::Escape) {
        for i in buffer.iter_mut() {
            *i = 0x0D92F4; // background sky color
        }

        // Update player physics and input controls
        player.update(&window, &test_chunk);

        // Calculate camera offsets dynamically to center the camera on the player
        let camera_offset_x = 160 - (player.x * 16.0) as i32 + (player.z * 16.0) as i32;
        let camera_offset_y = 200 - (player.x * 8.0) as i32 - (player.z * 8.0) as i32 + (player.y * 15.0) as i32;

        // Render the chunk using the dynamic camera offsets
        test_chunk.render(&mut buffer, WIDTH, &texture_manager, camera_offset_x, camera_offset_y);

        // Render the player aligned to the dynamic camera offsets (this locks the player to screen center)
        player.draw(&mut buffer, WIDTH, &player_texture, camera_offset_x, camera_offset_y);

        // We unwrap here as we want this code to exit if it fails.
        window
            .update_with_buffer(&buffer, WIDTH, HEIGHT)
            .unwrap();
    }

    // shows RAM usage.
    println!("Current RAM usage: {} bytes", ALLOCATOR.allocated());
}

