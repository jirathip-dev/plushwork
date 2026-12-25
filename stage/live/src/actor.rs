use engine_app::Gpu;
use engine_render::{Instance, Mat4, Scene, Vec2, Vec3};

use crate::land::Land;
use crate::play::{Pace, Player, Wish};
use crate::poses::{Motion, pace};
use crate::props::splash;
pub use crate::stock::Order;
use crate::tailor::Tailor;

const POP: f32 = 0.55;
const UNSEWN: Pace = Pace { walk: 1.0, run: 2.0, float: 0.5 };

/// One character: who sews it, where it is, and how it moves.
pub struct Actor {
    pub tailor: Tailor,
    pub player: Player,
    motion: Motion,
    time: f32,
    popped: f32,
}

fn popped(age: f32) -> f32 {
    let t = (age / POP).clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3) * (t * 9.0).cos()
}

impl Actor {
    pub fn new(land: &impl Land, at: Vec2, facing: f32) -> Self {
        Self {
            tailor: Tailor::default(),
            player: Player::new(land, at, facing),
            motion: Motion::default(),
            time: 0.0,
            popped: POP,
        }
    }

    /// Takes a new order, if there is one, and sews one step of the last.
    pub fn sew(&mut self, order: Option<&Order>, gpu: &mut Gpu) {
        if let Some(order) = order {
            self.tailor.take(order);
        }
        if self.tailor.stitch(gpu) {
            self.popped = 0.0;
        }
    }

    /// Puts it somewhere else, where it pops up as if just sewn.
    pub fn appear(&mut self, land: &impl Land, at: Vec2, facing: f32) {
        self.player = Player::new(land, at, facing);
        self.popped = 0.0;
    }

    pub fn step(&mut self, land: &impl Land, wish: &Wish, dt: f32) {
        self.time += dt;
        self.popped += dt;
        let pace = self.tailor.worn.as_ref().map_or(UNSEWN, pace);
        self.player.step(land, wish, pace, dt);
        let high = land.seat().map_or(0.0, |seat| seat.high);
        self.motion.step(&self.player, pace, high, dt);
    }

    pub(crate) fn tall(&self) -> f32 {
        self.tailor.worn.as_ref().map_or(1.0, |worn| worn.sewn.height())
    }

    pub fn draw(&self, scene: &mut Scene) {
        let (paddles, lift) = self.motion.afloat(self.time);
        splash(scene, self.player.at, paddles, self.time);
        if let Some(worn) = &self.tailor.worn {
            let (pose, look) = self.motion.pose(worn, &self.player, self.time);
            let palette = worn.sewn.palette(&pose, &look);
            let size = popped(self.popped);
            let place = Mat4::from_translation(self.player.at + Vec3::Y * lift)
                * Mat4::from_rotation_y(self.player.facing)
                * Mat4::from_scale(Vec3::new(2.0 - size, size, 2.0 - size));
            worn.toy.figures(&palette, Instance::new(place, [1.0; 4]), true).for_each(|part| scene.figure(part));
        }
    }
}
