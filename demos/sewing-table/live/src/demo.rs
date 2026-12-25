use engine_app::{App, Gpu, Next, Turn};
use engine_render::{
    Atmosphere, ContactShadows, EnvironmentLight, Hit, Instance, Light, LightBounce, Look, Mat4, Ray, Scene,
    SmoothEdges, Vec2, Vec3, pick,
};

use crate::camera::Camera;
use crate::island::Island;
use crate::island::ground::{REACH, height};
use crate::play::{Doing, Pace, Player, Wish};
use crate::poses::{Motion, pace};
use crate::tailor::Tailor;
use crate::talk;

const SPAWN: f32 = 0.0;
const POP: f32 = 0.55;
const SLOW: f32 = 0.026;
const PATIENCE: f32 = 1.5;
pub const PLAINEST: u8 = 3;

pub struct Demo {
    tailor: Tailor,
    island: Island,
    player: Player,
    motion: Motion,
    camera: Camera,
    time: f32,
    popped: f32,
    slow: f32,
    plain: u8,
}

fn popped(age: f32) -> f32 {
    let t = (age / POP).clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3) * (t * 9.0).cos()
}

fn tapped(eye: &engine_render::Eye, at: Vec2, size: Vec2) -> Option<Vec2> {
    met(Ray::from_screen(eye, at * size, size)?)
}

fn met(ray: Ray) -> Option<Vec2> {
    let ground = |at: Vec2| (at.length() < REACH * 1.5).then(|| height(at).max(0.0));
    let at = match pick(ray, 60.0, ground, &[]) {
        Some(Hit::Ground(at)) => at,
        _ if ray.along.y < -1e-3 => ray.at(-ray.from.y / ray.along.y),
        _ => return None,
    };
    Some(Vec2::new(at.x, at.z))
}

impl Demo {
    pub fn new(gpu: &mut Gpu) -> Self {
        (gpu.modules.exposure.min, gpu.modules.exposure.max) = (1.0, 1.0);
        let player = Player::new(Vec2::ZERO, SPAWN);
        Self {
            tailor: Tailor::default(),
            island: Island::new(gpu),
            camera: Camera::new(&player),
            player,
            motion: Motion::default(),
            time: 0.0,
            popped: POP,
            slow: 0.0,
            plain: 0,
        }
    }

    fn judge(&mut self, dt: f32) {
        let late = dt > SLOW && !self.tailor.busy() && self.time > 4.0;
        self.slow = (self.slow + if late { dt } else { -dt }).max(0.0);
        if self.slow > PATIENCE {
            self.slow = 0.0;
            self.plain = (self.plain + 1).min(PLAINEST);
        }
    }

    fn look(&self) -> Look {
        let rich = self.plain == 0;
        Look {
            environment: Some(EnvironmentLight { ground: [0.20, 0.24, 0.12], ..EnvironmentLight::default() }),
            contact: rich.then_some(ContactShadows { length: 0.12 }),
            bounce: rich.then(LightBounce::default),
            soft_occlusion: rich,
            edges: (self.plain < PLAINEST).then(SmoothEdges::default),
            ..Look::default()
        }
    }

    fn scene(&self, eye: engine_render::Eye) -> Scene {
        let light = Light { towards: Vec3::new(-0.62, 0.66, 0.62), colour: [3.3, 2.6, 1.85] };
        let air = Atmosphere { cloud_cover: 0.5, fog_start: 30.0, fog_density: 0.004, ..Atmosphere::clear_day() };
        let mut scene = Scene::new(eye, light, [0.25, 0.47, 0.76], [0.25, 0.27, 0.32])
            .with_shadow_range(26.0)
            .with_atmosphere(air)
            .with_time(self.time);
        self.island.draw(&mut scene, self.time);
        Island::splash(&mut scene, self.player.at, self.motion.afloat(self.time).0, self.time);
        if let Some(worn) = &self.tailor.worn {
            let (pose, look) = self.motion.pose(worn, &self.player, self.time);
            let palette = worn.sewn.palette(&pose, &look);
            let size = popped(self.popped);
            let place = Mat4::from_translation(self.player.at + Vec3::Y * self.motion.afloat(self.time).1)
                * Mat4::from_rotation_y(self.player.facing)
                * Mat4::from_scale(Vec3::new(2.0 - size, size, 2.0 - size));
            worn.toy.figures(&palette, Instance::new(place, [1.0; 4]), true).for_each(|part| scene.figure(part));
        }
        scene.look(self.look());
        scene
    }
}

impl App for Demo {
    type Action = u8;

    fn frame(&mut self, turn: &Turn<u8>, gpu: &mut Gpu) -> Next {
        let heard = talk::hear();
        if let Some(order) = &heard.order {
            self.tailor.take(order);
        }
        if self.tailor.stitch(gpu) {
            self.popped = 0.0;
        }
        let dt = turn.dt.min(0.05);
        self.time += dt;
        self.popped += dt;
        self.judge(turn.dt);
        let side = |pixels: u32| f32::from(u16::try_from(pixels.max(1)).unwrap_or(u16::MAX));
        let screen = Vec2::new(side(turn.size.0), side(turn.size.1));
        let aspect = screen.x / screen.y;
        self.camera.play(heard.playing);
        self.camera.turn(heard.turn);
        let wish = Wish {
            stick: self.camera.steer(heard.stick),
            hurry: heard.hurry,
            goal: heard.tap.and_then(|tap| tapped(&self.camera.eye(aspect), tap, screen)),
            act: heard.act,
        };
        let worn = self.tailor.worn.as_ref();
        let pace = worn.map_or(Pace { walk: 1.0, run: 2.0, float: 0.5 }, pace);
        self.player.step(&wish, pace, dt);
        self.motion.step(&self.player, pace, dt);
        self.camera.step(&self.player, worn.map_or(1.0, |worn| worn.sewn.height()), aspect, dt);
        let drawn = gpu.render_ahead(&self.scene(self.camera.eye(aspect)));
        talk::tell(self.tailor.busy(), worn.map(|worn| worn.cost), self.plain, self.player.doing == Doing::Swim);
        if let Err(why) = drawn {
            talk::fail(&why.to_string());
            return Next::Quit;
        }
        Next::Go
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_meets_the_ground_and_the_far_sea_but_not_the_sky() {
        let from = Vec3::new(0.0, 2.0, 0.0);
        let towards = |along: Vec3| met(Ray { from, along: along.normalize() });
        let near = towards(Vec3::new(0.0, -1.0, 1.0)).unwrap();
        assert!((1.0..2.0).contains(&near.y), "{near}");
        let far = towards(Vec3::new(0.0, -0.02, 1.0)).unwrap();
        assert!((far.y - 100.0).abs() < 1.0, "{far}");
        assert!(towards(Vec3::new(0.0, 0.1, 1.0)).is_none());
    }
}
