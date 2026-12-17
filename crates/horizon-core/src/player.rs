use crate::camera::Camera;
use glam::Vec3;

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

    pub fn update(&mut self, input: PlayerInput, delta_seconds: f32) {
        let dt = delta_seconds.clamp(0.0, 0.1);

        let mut movement = Vec3::ZERO;

        if input.forward {
            movement.z += 1.0;
        }
        if input.backward {
            movement.z -= 1.0;
        }
        if input.right {
            movement.x += 1.0;
        }
        if input.left {
            movement.x -= 1.0;
        }

        if movement.length_squared() > 0.0 {
            movement = movement.normalize();
        }

        let speed = if input.sneak {
            self.walk_speed * self.sneak_multiplier
        } else if input.sprint {
            self.walk_speed * self.sprint_multiplier
        } else {
            self.walk_speed
        };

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
}