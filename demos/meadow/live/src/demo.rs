use engine_app::{App, Gpu, Next, Turn};
use engine_render::{Atmosphere, Eye, Light, Scene, Vec3};
use stage::land::smooth;
use stage::play::{Doing, flat};
use stage::visit::Visit;

use crate::colours::{Colours, mixed};
use crate::flock::Flock;
use crate::glow::Glow;
use crate::ground::{Meadow, REACH, START, height};
use crate::quilt::{Family, Patch, patches};
use crate::show::Field;
use crate::sound::Sound;
use crate::talk::{ring, tell};
use crate::thread::{GREEN, Thread};

const NOTE_EVERY: f32 = 0.55;
const STRIDE: f32 = 0.42;
const BESIDE: f32 = 1.9;
const SPREADS: f32 = 11.0;

#[derive(Default)]
struct Ears {
    wound: f32,
    note: u32,
    walked: f32,
    foot: u32,
    spread: u32,
    wet: bool,
}

pub(crate) struct Demo {
    visit: Visit,
    field: Field,
    colours: Colours,
    thread: Thread,
    flock: Flock,
    glow: Glow,
    ears: Ears,
    since: f32,
}

impl Demo {
    pub(crate) fn new(gpu: &mut Gpu) -> Self {
        (gpu.modules.exposure.min, gpu.modules.exposure.max) = (1.0, 1.0);
        let near: Vec<Patch> = patches().filter(|(_, near)| *near).map(|(patch, _)| patch).collect();
        Self {
            visit: Visit::new(&Meadow, START, std::f32::consts::PI),
            field: Field::new(gpu, &near),
            colours: Colours::new(near.iter()),
            thread: Thread::new(&GREEN),
            flock: Flock::new(&Meadow),
            glow: Glow::default(),
            ears: Ears::default(),
            since: 0.0,
        }
    }

    fn listen(&mut self, woke: usize) {
        let (player, ears) = (&self.visit.actor.player, &mut self.ears);
        if self.thread.wound > ears.wound + NOTE_EVERY {
            ears.wound = self.thread.wound;
            ring(Sound::Wind(ears.note));
            ears.note += 1;
        }
        if woke > 0 && self.thread.done() {
            ring(Sound::Spread(ears.spread));
            ears.spread += 1;
        }
        let wet = player.doing == Doing::Swim;
        if wet && !ears.wet {
            ring(Sound::Splash);
        }
        ears.wet = wet;
        if player.walked > ears.walked + STRIDE {
            ears.walked = player.walked;
            if player.doing == Doing::Stand {
                ring(Sound::Step(ears.foot % 2));
                ears.foot += 1;
            }
        }
    }

    fn play(&mut self, eye: &Eye, dt: f32) {
        let was = self.thread.done();
        let who = flat(self.visit.actor.player.at);
        self.thread.step(who, dt);
        let spool = self.thread.spool();
        self.glow.step(who.distance(spool), self.thread.done(), dt);
        if self.thread.wound > 0.05 && !was {
            self.colours.wake(Family::Green, spool, BESIDE, 6.0);
        }
        if self.thread.done() {
            if !was {
                self.colours.wake(Family::Green, spool, SPREADS * 1.6, 5.0);
                self.flock.come(spool);
            }
            self.since += dt;
        }
        let woke = self.colours.step(dt);
        self.listen(woke);
        let seen_from = flat(eye.view.inverse().w_axis.truncate());
        self.flock.step(&Meadow, &self.visit.actor.player, seen_from, dt);
    }

    fn report(&self, eye: &Eye) {
        let spool = self.thread.spool();
        let seen = eye.view.transform_point3(Vec3::new(spool.x, height(spool), spool.y));
        let wound = self.thread.wound / self.thread.length().max(1.0);
        tell(wound, self.flock.count(), seen.x.atan2(-seen.z), (1.0 / eye.proj.x_axis.x).atan());
    }

    fn scene(&self, eye: Eye) -> Scene {
        let share = 0.4 * smooth(0.0, 4.0, self.since);
        let light =
            Light { towards: Vec3::new(-0.62, 0.66, 0.62), colour: mixed([2.45, 2.38, 2.25], [3.3, 2.6, 1.85], share) };
        let horizon = mixed([0.74, 0.74, 0.73], [0.76, 0.85, 0.90], share);
        let air =
            Atmosphere { cloud_cover: 0.6, fog_start: 24.0, fog_density: 0.012, horizon, ..Atmosphere::clear_day() };
        let sky = mixed([0.50, 0.51, 0.52], [0.25, 0.47, 0.76], share);
        let mut scene = Scene::new(eye, light, sky, mixed([0.30, 0.30, 0.31], [0.25, 0.27, 0.32], share))
            .with_shadow_range(26.0)
            .with_atmosphere(air)
            .with_time(self.visit.time);
        self.field.draw(&mut scene, &self.colours);
        self.field.wind(&mut scene, &self.thread, self.visit.time);
        self.glow.draw(&mut scene, self.thread.spool(), self.visit.time);
        self.flock.draw(&mut scene);
        self.visit.actor.draw(&mut scene);
        scene.look(self.visit.look());
        scene
    }
}

impl App for Demo {
    type Action = u8;

    fn frame(&mut self, turn: &Turn<u8>, gpu: &mut Gpu) -> Next {
        let (eye, dt) = self.visit.step(&Meadow, REACH * 1.2, turn, gpu);
        self.visit.waits = self.visit.actor.tailor.worn.is_none() || self.flock.sew(gpu);
        self.play(&eye, dt);
        self.report(&eye);
        self.visit.show(&self.scene(eye), gpu)
    }
}
