pub struct Player {
    // 3D position in World Coordinates (1.0 = 1 block width/height)
    pub x: f32,
    pub y: f32,
    pub z: f32,

    // Velocity for movement physics
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,

    // Animation states
    pub current_frame: u32,
    pub is_moving: bool,
}

impl Player {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self {
            x,
            y,
            z,
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
            current_frame: 0,
            is_moving: false,
        }
    }

    /// Updates player physics (gravity, collision with blocks, keyboard movement)
    pub fn update(&mut self, window: &minifb::Window, chunk: &crate::chunk::Chunk) {
        let speed = 0.06;
        self.vx = 0.0;
        self.vz = 0.0;
        self.is_moving = false;

        // 1. WASD Input handling aligned to isometric axes
        if window.is_key_down(minifb::Key::W) {
            self.vx -= speed;
            self.vz -= speed;
            self.is_moving = true;
        }
        if window.is_key_down(minifb::Key::S) {
            self.vx += speed;
            self.vz += speed;
            self.is_moving = true;
        }
        if window.is_key_down(minifb::Key::A) {
            self.vx -= speed;
            self.vz += speed;
            self.is_moving = true;
        }
        if window.is_key_down(minifb::Key::D) {
            self.vx += speed;
            self.vz -= speed;
            self.is_moving = true;
        }

        // Apply simple gravity
        self.vy -= 0.02;

        // 2. X Axis Movement and Collision Resolution
        self.x += self.vx;
        let px = self.x.round() as i32;
        let py = self.y.round() as i32;
        let pz = self.z.round() as i32;
        if let Some(idx) = chunk.get_block_index(px, pz, py) {
            if chunk.blocks[idx].block_type != crate::block::BlockType::Air {
                self.x -= self.vx; // step back
            }
        }

        // 3. Z Axis Movement and Collision Resolution
        self.z += self.vz;
        let px = self.x.round() as i32;
        let pz = self.z.round() as i32;
        if let Some(idx) = chunk.get_block_index(px, pz, py) {
            if chunk.blocks[idx].block_type != crate::block::BlockType::Air {
                self.z -= self.vz; // step back
            }
        }

        // 4. Y Axis (Vertical) Movement and Gravity/Jump Resolution
        self.y += self.vy;
        let py = self.y.round() as i32;
        if let Some(idx) = chunk.get_block_index(px, pz, py) {
            if chunk.blocks[idx].block_type != crate::block::BlockType::Air {
                self.y -= self.vy; // land
                self.vy = 0.0;

                // Jump logic if standing on solid ground
                if window.is_key_down(minifb::Key::Space) {
                    self.vy = 0.35;
                }
            }
        }
    }

    /// Renders the 64x64 player sprite to the screen centered at their 2.5D position
    pub fn draw(
        &self,
        screen_buffer: &mut [u32],
        screen_width: usize,
        player_texture: &[u32],
        camera_offset_x: i32,
        camera_offset_y: i32,
    ) {
        // Convert world floating point coordinates to 2.5D isometric screen coordinates
        let bx = camera_offset_x + (self.x * 16.0) as i32 - (self.z * 16.0) as i32;
        let by = camera_offset_y + (self.x * 8.0) as i32 + (self.z * 8.0) as i32 - (self.y * 15.0) as i32;

        // Center the 64x64 sprite: subtract 32 from X, 63 from Y (align feet to ground block)
        let start_x = bx - 32;
        let start_y = by - 63;

        let screen_height = screen_buffer.len() / screen_width;

        // Draw 64x64 sprite with screen bounds clipping
        for ty in 0..64 {
            for tx in 0..64 {
                let px = start_x + tx;
                let py = start_y + ty;
                if px >= 0 && px < screen_width as i32 && py >= 0 && py < screen_height as i32 {
                    let pixel_color = player_texture[tx as usize + (ty as usize * 64)];
                    // Draw non-transparent pixels
                    if pixel_color != 0x00000000 {
                        let index = px as usize + (py as usize * screen_width);
                        screen_buffer[index] = pixel_color;
                    }
                }
            }
        }
    }
}
