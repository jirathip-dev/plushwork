use engine_app::FollowCamera;
use engine_render::{Eye, Vec2, Vec3};

use crate::island::ground::height;
use crate::island::things::THINGS;
use crate::play::{Player, turned};

const GLIDE: f32 = 1.6;
const STEP: f32 = 0.18;
const TOWARDS: f32 = 2.2;

/// The visitor's eye: in front of a toy that is being made, behind one that walks.
pub struct Camera {
    follow: FollowCamera,
    glide: f32,
    idle: f32,
    playing: bool,
}

fn clear(from: Vec3, way: Vec3, far: f32) -> f32 {
    let mut free = STEP;
    while free < far {
        let at = from + way * (free + 0.15);
        let over = Vec2::new(at.x, at.z);
        let tree = |thing: &crate::island::things::Thing| {
            at.y < height(thing.at) + 0.6 * thing.size
                && thing.solid().any(|(middle, round)| over.distance(middle) < round)
        };
        if at.y < height(over).max(0.0) + 0.12 || THINGS.iter().any(tree) {
            return free;
        }
        free += STEP;
    }
    far
}

impl Camera {
    pub fn new(player: &Player) -> Self {
        let mut follow = FollowCamera::new(player.at + Vec3::Y * 0.6, 0.35 - player.facing, 3.2);
        follow.pitch = 0.16;
        Self { follow, glide: 0.0, idle: 0.0, playing: false }
    }

    pub fn play(&mut self, playing: bool) {
        if self.playing != playing {
            (self.playing, self.glide) = (playing, GLIDE);
        }
    }

    pub fn turn(&mut self, by: Vec2) {
        if by != Vec2::ZERO {
            self.follow.turn(by.x, by.y);
            self.follow.pitch = self.follow.pitch.clamp(-0.05, 0.95);
            (self.glide, self.idle) = (0.0, 0.0);
        }
    }

    pub fn steer(&self, stick: Vec2) -> Vec2 {
        self.follow.steer(stick)
    }

    pub fn step(&mut self, player: &Player, tall: f32, aspect: f32, dt: f32) {
        self.idle += dt;
        let narrow = (1.0 / aspect.clamp(0.4, 1.0)).sqrt();
        let (yaw, pitch, far) = if self.playing {
            (std::f32::consts::PI - player.facing, 0.30, tall * 2.0 + 1.5)
        } else {
            (0.35 - player.facing, 0.16, tall * 1.6 * narrow + 0.35)
        };
        let ease = |rate: f32| 1.0 - (-rate * dt).exp();
        self.follow.distance += (far - self.follow.distance) * ease(4.0);
        if self.glide > 0.0 {
            self.glide -= dt;
            self.follow.turn(turned(self.follow.yaw, yaw) * ease(4.5), (pitch - self.follow.pitch) * ease(4.5));
        } else if self.playing && self.idle > 0.9 && player.walking() {
            let off = turned(self.follow.yaw, yaw);
            let off = if off.abs() > TOWARDS && !player.sent() { 0.0 } else { off };
            self.follow.turn(off.clamp(-1.0, 1.0) * ease(1.3), (pitch - self.follow.pitch) * ease(0.6));
        }
        let high = if self.playing { 0.62 } else { 0.50 };
        self.follow.follow(player.at + Vec3::Y * tall * high, dt, clear);
    }

    pub fn eye(&self, aspect: f32) -> Eye {
        self.follow.eye(aspect)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::{Pace, Wish};

    #[test]
    fn a_view_turned_away_comes_back_behind_someone_who_walks_on() {
        let (dt, pace) = (1.0 / 60.0, Pace { walk: 0.4, run: 0.8, float: 0.4 });
        let mut player = Player::new(Vec2::ZERO, 0.0);
        let mut camera = Camera::new(&player);
        camera.play(true);
        camera.turn(Vec2::new(1.5, 5.0));
        assert!(camera.follow.pitch < 1.0);
        for _ in 0..600 {
            player.step(&Wish { stick: Vec2::Y, ..Wish::default() }, pace, dt);
            camera.step(&player, 1.0, 1.0, dt);
        }
        let behind = std::f32::consts::PI - player.facing;
        assert!(turned(camera.follow.yaw, behind).abs() < 0.1);
        assert!((camera.follow.pitch - 0.30).abs() < 0.1);
    }

    #[test]
    fn holding_back_walks_towards_the_view_and_not_in_circles() {
        let (dt, pace) = (1.0 / 60.0, Pace { walk: 0.8, run: 1.6, float: 0.4 });
        let mut player = Player::new(Vec2::ZERO, 0.0);
        let mut camera = Camera::new(&player);
        camera.play(true);
        for step in 0..360 {
            let stick = if step < 120 { Vec2::ZERO } else { camera.steer(Vec2::NEG_Y) };
            player.step(&Wish { stick, ..Wish::default() }, pace, dt);
            camera.step(&player, 1.0, 1.0, dt);
        }
        assert!(Vec2::new(player.at.x, player.at.z).length() > 2.4, "{}", player.at);
    }
}
