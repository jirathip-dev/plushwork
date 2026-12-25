use engine_app::{Gpu, Next, Turn};
use engine_render::{
    ContactShadows, EnvironmentLight, Eye, Hit, LightBounce, Look, Ray, Scene, SmoothEdges, Vec2, pick,
};

use crate::actor::Actor;
use crate::camera::Camera;
use crate::land::Land;
use crate::play::{Doing, Wish};
use crate::talk;

const SLOW: f32 = 0.026;
const PATIENCE: f32 = 1.5;
const PLAINEST: u8 = 3;

/// One visitor in a land: the character they made, what they see, and how rich the picture is.
pub struct Visit {
    pub actor: Actor,
    pub time: f32,
    /// Whether the demo still gets ready, so the page keeps its picture.
    pub waits: bool,
    camera: Camera,
    slow: f32,
    plain: u8,
}

fn tapped(land: &impl Land, reach: f32, eye: &Eye, at: Vec2, size: Vec2) -> Option<Vec2> {
    met(land, reach, Ray::from_screen(eye, at * size, size)?)
}

fn met(land: &impl Land, reach: f32, ray: Ray) -> Option<Vec2> {
    let ground = |at: Vec2| (at.length() < reach).then(|| land.height(at).max(0.0));
    let at = match pick(ray, 60.0, ground, &[]) {
        Some(Hit::Ground(at)) => at,
        _ if ray.along.y < -1e-3 => ray.at(-ray.from.y / ray.along.y),
        _ => return None,
    };
    Some(Vec2::new(at.x, at.z))
}

impl Visit {
    pub fn new(land: &impl Land, at: Vec2, facing: f32) -> Self {
        let actor = Actor::new(land, at, facing);
        Self { camera: Camera::new(&actor.player), actor, time: 0.0, waits: false, slow: 0.0, plain: 0 }
    }

    /// Takes in what the page asked for and lets a frame's time pass. `reach` is how far out the land goes.
    pub fn step(&mut self, land: &impl Land, reach: f32, turn: &Turn<u8>, gpu: &mut Gpu) -> (Eye, f32) {
        let heard = talk::hear();
        self.actor.sew(heard.order.as_ref(), gpu);
        let dt = turn.dt.min(0.05);
        self.time += dt;
        self.judge(turn.dt);
        let side = |pixels: u32| f32::from(u16::try_from(pixels.max(1)).unwrap_or(u16::MAX));
        let screen = Vec2::new(side(turn.size.0), side(turn.size.1));
        let aspect = screen.x / screen.y;
        self.camera.play(heard.playing);
        self.camera.turn(heard.turn);
        let goal = heard.tap.and_then(|tap| tapped(land, reach, &self.camera.eye(aspect), tap, screen));
        let wish =
            Wish { stick: self.camera.steer(heard.stick), hurry: heard.hurry, goal, act: heard.act, watch: None };
        self.actor.step(land, &wish, dt);
        self.camera.step(land, &self.actor.player, self.actor.tall(), aspect, dt);
        (self.camera.eye(aspect), dt)
    }

    fn judge(&mut self, dt: f32) {
        let late = dt > SLOW && !self.actor.tailor.busy() && self.time > 4.0;
        self.slow = (self.slow + if late { dt } else { -dt }).max(0.0);
        if self.slow > PATIENCE {
            self.slow = 0.0;
            self.plain = (self.plain + 1).min(PLAINEST);
        }
    }

    /// The richest look this device keeps up with.
    pub fn look(&self) -> Look {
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

    /// Shows the scene and tells the page how it goes.
    pub fn show(&self, scene: &Scene, gpu: &mut Gpu) -> Next {
        let drawn = gpu.render_ahead(scene);
        let tailor = &self.actor.tailor;
        let cost = tailor.worn.as_ref().map(|worn| worn.cost);
        talk::tell(tailor.busy() || self.waits, cost, self.plain, self.actor.player.doing == Doing::Swim);
        if let Err(why) = drawn {
            talk::fail(&why.to_string());
            return Next::Quit;
        }
        Next::Go
    }
}

#[cfg(test)]
mod tests {
    use engine_render::Vec3;

    use super::*;
    use crate::land::Flat;

    #[test]
    fn a_tap_meets_the_ground_and_the_far_sea_but_not_the_sky() {
        let from = Vec3::new(0.0, 2.0, 0.0);
        let towards = |along: Vec3| met(&Flat, 21.0, Ray { from, along: along.normalize() });
        let near = towards(Vec3::new(0.0, -1.0, 1.0)).unwrap();
        assert!((1.0..2.0).contains(&near.y), "{near}");
        let far = towards(Vec3::new(0.0, -0.02, 1.0)).unwrap();
        assert!((far.y - 100.0).abs() < 1.0, "{far}");
        assert!(towards(Vec3::new(0.0, 0.1, 1.0)).is_none());
    }
}
