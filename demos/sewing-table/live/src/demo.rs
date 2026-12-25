use engine_app::{App, Gpu, Next, Turn};
use engine_render::{Atmosphere, Eye, Light, Scene, Vec2, Vec3};
use stage::visit::Visit;

use crate::island::Island;
use crate::island::ground::{Isle, REACH};

const SPAWN: f32 = 0.0;

pub(crate) struct Demo {
    visit: Visit,
    island: Island,
}

impl Demo {
    pub(crate) fn new(gpu: &mut Gpu) -> Self {
        (gpu.modules.exposure.min, gpu.modules.exposure.max) = (1.0, 1.0);
        Self { visit: Visit::new(&Isle, Vec2::ZERO, SPAWN), island: Island::new(gpu) }
    }

    fn scene(&self, eye: Eye) -> Scene {
        let light = Light { towards: Vec3::new(-0.62, 0.66, 0.62), colour: [3.3, 2.6, 1.85] };
        let air = Atmosphere { cloud_cover: 0.5, fog_start: 30.0, fog_density: 0.004, ..Atmosphere::clear_day() };
        let mut scene = Scene::new(eye, light, [0.25, 0.47, 0.76], [0.25, 0.27, 0.32])
            .with_shadow_range(26.0)
            .with_atmosphere(air)
            .with_time(self.visit.time);
        self.island.draw(&mut scene, self.visit.time);
        self.visit.actor.draw(&mut scene);
        scene.look(self.visit.look());
        scene
    }
}

impl App for Demo {
    type Action = u8;

    fn frame(&mut self, turn: &Turn<u8>, gpu: &mut Gpu) -> Next {
        let (eye, _) = self.visit.step(&Isle, REACH * 1.5, turn, gpu);
        self.visit.show(&self.scene(eye), gpu)
    }
}
