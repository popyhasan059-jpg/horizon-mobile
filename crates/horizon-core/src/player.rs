use crate::camera::Camera;
use crate::collision::CollisionWorld;
use glam::Vec3;

const PLAYER_WIDTH: f32 = 0.6;
const PLAYER_HEIGHT: f32 = 1.8;
const EYE_HEIGHT: f32 = 1.62;
const MOVE_STEP: f32 = 0.2;

#[derive(Debug, Clone, Copy, Default)]
pub struct PlayerInput {
    pub forward: bool,
    pub backward: bool,
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub sneak: bool,
    pub sprint: bool,
}

#[derive(Debug, Clone)]
pub struct PlayerController {
    pub camera: Camera,
    pub walk_speed: f32,
    pub sprint_multiplier: f32,
    pub sneak_multiplier: f32,
    pub gravity: f32,
    pub jump_speed: f32,
    pub vertical_velocity: f32,
    pub ground_height: f32,
    pub is_grounded: bool,
}

impl PlayerController {
    pub fn new(width: u32, height: u32) -> Self {
        let camera = Camera::new(width, height);
        let ground_height = camera.position.y;

        Self {
            camera,
            walk_speed: 4.3,
            sprint_multiplier: 1.3,
            sneak_multiplier: 0.3,
            gravity: 18.0,
            jump_speed: 6.5,
            vertical_velocity: 0.0,
            ground_height,
            is_grounded: true,
        }
    }

    // Original movement, retained for compatibility.
    pub fn update(&mut self, input: PlayerInput, delta_seconds: f32) {
        let dt = delta_seconds.clamp(0.0, 0.1);
        let mut movement = Vec3::ZERO;

        if input.forward { movement.z += 1.0; }
        if input.backward { movement.z -= 1.0; }
        if input.right { movement.x += 1.0; }
        if input.left { movement.x -= 1.0; }

        if movement.length_squared() > 0.0 {
            movement = movement.normalize();
        }

        let speed = self.current_speed(input);

        self.camera.move_forward(movement.z * speed * dt);
        self.camera.move_right(movement.x * speed * dt);

        if input.jump && self.is_grounded {
            self.jump();
        }

        if !self.is_grounded {
            self.vertical_velocity -= self.gravity * dt;
            self.camera.move_up(self.vertical_velocity * dt);

            if self.camera.position.y <= self.ground_height {
                self.camera.position.y = self.ground_height;
                self.vertical_velocity = 0.0;
                self.is_grounded = true;
            }
        }
    }

    // New voxel-collision movement.
    pub fn update_with_collision(
        &mut self,
        input: PlayerInput,
        delta_seconds: f32,
        world: &CollisionWorld,
    ) {
        let dt = delta_seconds.clamp(0.0, 0.1);

        let mut movement = Vec3::ZERO;

        if input.forward { movement.z += 1.0; }
        if input.backward { movement.z -= 1.0; }
        if input.right { movement.x += 1.0; }
        if input.left { movement.x -= 1.0; }

        if movement.length_squared() > 0.0 {
            movement = movement.normalize();
        }

        let yaw = self.camera.yaw_degrees.to_radians();

        let forward = Vec3::new(yaw.sin(), 0.0, -yaw.cos());
        let right = Vec3::new(yaw.cos(), 0.0, yaw.sin());

        let horizontal = (right * movement.x + forward * movement.z)
            * self.current_speed(input)
            * dt;

        // Resolve horizontal movement one axis at a time.
        self.move_with_collision(world, Vec3::new(horizontal.x, 0.0, 0.0));
        self.move_with_collision(world, Vec3::new(0.0, 0.0, horizontal.z));

        if input.jump && self.is_grounded {
            self.jump();
        }

        // Gravity keeps the player attached to the ground.
        self.vertical_velocity -= self.gravity * dt;
        self.is_grounded = false;

        let vertical_move = self.vertical_velocity * dt;
        self.move_with_collision(
            world,
            Vec3::new(0.0, vertical_move, 0.0),
        );
    }

    fn current_speed(&self, input: PlayerInput) -> f32 {
        if input.sneak {
            self.walk_speed * self.sneak_multiplier
        } else if input.sprint {
            self.walk_speed * self.sprint_multiplier
        } else {
            self.walk_speed
        }
    }

    fn move_with_collision(
        &mut self,
        world: &CollisionWorld,
        movement: Vec3,
    ) {
        let distance = movement.length();

        if distance <= 0.00001 {
            return;
        }

        let steps = (distance / MOVE_STEP).ceil() as usize;
        let step = movement / steps as f32;

        for _ in 0..steps {
            let next_position = self.camera.position + step;

            if self.player_box_collides(world, next_position) {
                if step.y < 0.0 {
                    self.vertical_velocity = 0.0;
                    self.is_grounded = true;
                } else if step.y > 0.0 {
                    self.vertical_velocity = 0.0;
                }

                break;
            }

            self.camera.position = next_position;
        }
    }

    fn player_box_collides(
        &self,
        world: &CollisionWorld,
        eye_position: Vec3,
    ) -> bool {
        let half_width = PLAYER_WIDTH * 0.5;
        let feet_y = eye_position.y - EYE_HEIGHT;

        let min = Vec3::new(
            eye_position.x - half_width,
            feet_y,
            eye_position.z - half_width,
        );

        let max = Vec3::new(
            eye_position.x + half_width,
            feet_y + PLAYER_HEIGHT,
            eye_position.z + half_width,
        );

        world.collides_aabb(min, max)
    }

    pub fn jump(&mut self) {
        if self.is_grounded {
            self.vertical_velocity = self.jump_speed;
            self.is_grounded = false;
        }
    }

    pub fn look_around(&mut self, yaw_delta: f32, pitch_delta: f32) {
        self.camera.rotate_by(yaw_delta, pitch_delta);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Block, Chunk, ChunkPosition};
    use std::collections::HashMap;

    #[test]
    fn player_starts_grounded() {
        let player = PlayerController::new(1280, 720);
        assert!(player.is_grounded);
        assert!(player.camera.position.is_finite());
    }

    #[test]
    fn player_moves_forward() {
        let mut player = PlayerController::new(1280, 720);
        let start = player.camera.position;

        player.update(
            PlayerInput {
                forward: true,
                ..Default::default()
            },
            0.1,
        );

        assert!(player.camera.position.z < start.z);
    }

    #[test]
    fn diagonal_movement_is_normalized() {
        let mut player = PlayerController::new(1280, 720);
        let start = player.camera.position;

        player.update(
            PlayerInput {
                forward: true,
                right: true,
                ..Default::default()
            },
            0.1,
        );

        let moved = player.camera.position - start;
        assert!((moved.length() - player.walk_speed * 0.1).abs() < 0.001);
    }

    #[test]
    fn player_can_jump() {
        let mut player = PlayerController::new(1280, 720);
        player.jump();

        assert!(!player.is_grounded);
        assert!(player.vertical_velocity > 0.0);
    }

    #[test]
    fn player_can_look_around() {
        let mut player = PlayerController::new(1280, 720);
        player.look_around(30.0, 10.0);

        assert_eq!(player.camera.yaw_degrees, 30.0);
        assert_eq!(player.camera.pitch_degrees, 10.0);
    }

    #[test]
    fn collision_update_lands_on_world_floor() {
        let chunks = HashMap::new();
        let world = CollisionWorld::new(&chunks);
        let mut player = PlayerController::new(1280, 720);

        for _ in 0..100 {
            player.update_with_collision(
                PlayerInput::default(),
                0.1,
                &world,
            );
        }

        assert!(player.is_grounded);
        assert!((player.camera.position.y - EYE_HEIGHT).abs() < 0.02);
    }

    #[test]
    fn collision_update_stops_at_wall() {
        let mut chunk = Chunk::new();
        chunk.set(1, 1, 5, Block::Stone);

        let mut chunks = HashMap::new();
        chunks.insert(ChunkPosition::new(0, 0), chunk);

        let world = CollisionWorld::new(&chunks);
        let mut player = PlayerController::new(1280, 720);

        for _ in 0..20 {
            player.update_with_collision(
                PlayerInput {
                    right: true,
                    ..Default::default()
                },
                0.1,
                &world,
            );
        }

        assert!(player.camera.position.x <= 0.701);
    }
}