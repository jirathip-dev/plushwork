use engine_render::{Emitter, PointLight, Scene, Vec2, Vec3};

use crate::ground::height;

const CALLS_FROM: f32 = 2.6;
const NEAR: f32 = 0.3;
const PULSE: f32 = 2.6;

#[derive(Default)]
pub(crate) struct Glow {
    pub strong: f32,
}

impl Glow {
    pub(crate) fn step(&mut self, gap: f32, done: bool, dt: f32) {
        let wanted = match (done, gap > CALLS_FROM) {
            (true, _) => 0.0,
            (false, true) => 1.0,
            (false, false) => NEAR,
        };
        self.strong += (wanted - self.strong) * (1.0 - (-2.5 * dt).exp());
    }

    pub(crate) fn draw(&self, scene: &mut Scene, spool: Vec2, time: f32) {
        if self.strong < 0.02 {
            return;
        }
        let beat = self.strong * (0.8 + 0.2 * (time * PULSE).sin());
        let at = Vec3::new(spool.x, height(spool) + 0.3, spool.y);
        let shine = |share: f32| [0.50, 1.6, 0.16, share * beat];
        scene.emitter(Emitter {
            seed: 21,
            at,
            time: time + 4.0,
            count: 8,
            life: 2.4,
            scatter: 0.05,
            velocity: Vec3::ZERO,
            spread: 0.0,
            colour: [shine(0.0), shine(0.24), shine(0.0)],
            size: [0.35, 0.75, 1.0],
            ..Emitter::default()
        });
        let spark = |share: f32| [0.30, 1.25, 0.06, share * beat];
        scene.emitter(Emitter {
            seed: 22,
            at,
            time: time + 4.0,
            count: 46,
            life: 2.6,
            scatter: 0.26,
            velocity: Vec3::Y * 1.0,
            spread: 0.14,
            colour: [spark(0.0), spark(1.0), spark(0.0)],
            size: [0.05, 0.085, 0.03],
            soft: 0.03,
            ..Emitter::default()
        });
        scene.point_light(PointLight {
            position: at + Vec3::Y * 0.5,
            colour: [0.7 * beat, 2.4 * beat, 0.3 * beat],
            radius: 2.8,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(gap: f32, done: bool, mut glow: Glow) -> Glow {
        (0..240).for_each(|_| glow.step(gap, done, 1.0 / 60.0));
        glow
    }

    #[test]
    fn it_calls_from_afar_dims_beside_somebody_and_goes_out_when_wound() {
        let far = after(6.0, false, Glow::default());
        assert!(far.strong > 0.95);
        let near = after(1.5, false, far);
        assert!((0.2..0.4).contains(&near.strong));
        assert!(after(1.5, true, near).strong < 0.02);
    }
}
