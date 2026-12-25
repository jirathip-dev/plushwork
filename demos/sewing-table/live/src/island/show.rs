use engine_app::Gpu;
use engine_render::{Coat, CoatId, Emitter, Instance, Mat4, MaterialId, MeshId, PointLight, Scene, Vec2, Vec3, Vertex};
use stage::land::Land;
use stage::props::{Props, byte, felt, furry, vertices, water};
use stage::shapes::flower;

use super::ground::{Isle, REACH, cover, height};
use super::things::{FIRE, THINGS};

const CELLS: u16 = 190;
const AROUND: u16 = 96;
const RINGS: [f32; 32] = [
    6.0, 6.5, 7.0, 7.4, 7.8, 8.1, 8.4, 8.7, 9.0, 9.3, 9.6, 9.9, 10.2, 10.5, 10.8, 11.2, 11.6, 12.0, 12.5, 13.0, 14.0,
    15.5, 17.0, 20.0, 25.0, 33.0, 45.0, 70.0, 110.0, 180.0, 300.0, 480.0,
];
const GRASS: Vec3 = Vec3::new(0.09, 0.25, 0.05);
const MEADOW: Vec3 = Vec3::new(0.20, 0.34, 0.06);
const SAND: Vec3 = Vec3::new(0.72, 0.56, 0.36);
const ROCK: Vec3 = Vec3::new(0.24, 0.17, 0.12);
const PETALS: [[f32; 4]; 4] =
    [[0.95, 0.92, 0.85, 1.0], [0.92, 0.55, 0.60, 1.0], [0.95, 0.75, 0.25, 1.0], [0.60, 0.55, 0.90, 1.0]];

/// The island on a device, ready to draw.
pub struct Island {
    ground: MeshId,
    grass: CoatId,
    sea: MeshId,
    cloth: MaterialId,
    water: MaterialId,
    props: Props,
    flowers: MeshId,
    bed: Vec<Instance>,
}

fn paint(at: Vec2) -> [u8; 4] {
    let [grass, sand, rock] = cover(at);
    let patchy = 0.5 + 0.5 * (at.x * 0.9 + (at.y * 0.7).sin()).sin() * (at.y * 1.1).cos();
    let wet = (height(at) * 3.2 + 0.35).clamp(0.45, 1.0);
    let crack = (at.x * 9.0 + (at.y * 4.0).sin() * 1.5).sin() * (at.y * 8.0 + (at.x * 3.0).cos()).cos();
    let layer = 0.85 + 0.45 * crack + 0.25 * (height(at) * 7.0 + crack).sin();
    let colour = GRASS.lerp(MEADOW, patchy) * grass + SAND * sand * wet + ROCK * rock * layer;
    let [r, g, b] = colour.to_array().map(byte);
    [r, g, b, 255]
}

fn land() -> (Vec<Vertex>, Vec<u32>, Vec<f32>) {
    let (mut spots, mut corners, mut grows) = (Vec::new(), Vec::new(), Vec::new());
    let wide = u32::from(CELLS) + 1;
    let place = |step: u16| (f32::from(step) / f32::from(CELLS) - 0.5) * 2.0 * (REACH - 1.5);
    for row in 0..=CELLS {
        for column in 0..=CELLS {
            let at = Vec2::new(place(column), place(row));
            let [grass, _, _] = cover(at);
            grows.push(((grass - 0.35) * 1.6).clamp(0.0, 1.0));
            spots.push(Vertex {
                at: [at.x, height(at), at.y],
                normal: Isle.normal(at).to_array(),
                uv: at.to_array(),
                colour: paint(at),
            });
            if row < CELLS && column < CELLS {
                let own = u32::from(row) * wide + u32::from(column);
                corners.extend([own, own + wide, own + 1, own + 1, own + wide, own + wide + 1]);
            }
        }
    }
    (spots, corners, grows)
}

fn sea() -> (Vec<Vertex>, Vec<u32>) {
    let (mut spots, mut corners) = (Vec::new(), Vec::new());
    let wide = u32::from(AROUND) + 1;
    for (ring, far) in (0_u32..).zip(RINGS) {
        for step in 0..=AROUND {
            let at = Vec2::from_angle(f32::from(step) / f32::from(AROUND) * std::f32::consts::TAU) * far;
            let shallow = 1.0 + height(at).min(0.0) * 1.5;
            let foam = if height(at) > -0.05 { 0.92 } else { shallow.clamp(0.0, 1.0) * 0.74 };
            spots.push(Vertex {
                at: [at.x, 0.0, at.y],
                normal: [0.0, 1.0, 0.0],
                uv: at.to_array(),
                colour: [255, 255, 255, byte(foam)],
            });
            if step < AROUND && far < 480.0 {
                let own = ring * wide + u32::from(step);
                corners.extend([own, own + 1, own + wide, own + 1, own + wide + 1, own + wide]);
            }
        }
    }
    (spots, corners)
}

fn chance(step: u16) -> f32 {
    ((f32::from(step) * 12.989).sin() * 43_758.547).fract().abs()
}

fn bed() -> Vec<Instance> {
    let spots = (0_u16..260).map(|step| {
        let [x, z, turn, size] = [0, 311, 622, 933].map(|by| chance(step + by));
        (Vec2::new(x - 0.5, z - 0.5) * 17.0, turn * 6.0, 0.8 + size * 0.7, usize::from(step % 4))
    });
    let clear = |at: Vec2| THINGS.iter().all(|thing| at.distance(thing.at) > 0.9 * thing.size);
    let clumped = |at: Vec2| (at.x * 0.8 + 0.4).sin() * (at.y * 0.9).cos() > 0.12;
    let kept = spots.filter(|(at, ..)| cover(*at)[0] > 0.9 && clear(*at) && clumped(*at));
    let placed = kept.map(|(at, turn, size, tint)| {
        let place = Mat4::from_translation(Vec3::new(at.x, height(at), at.y));
        let place = place * Mat4::from_rotation_y(turn) * Mat4::from_scale(Vec3::splat(size));
        Instance::new(place, PETALS.get(tint).copied().unwrap_or([1.0; 4]))
    });
    placed.collect()
}

impl Island {
    pub fn new(gpu: &mut Gpu) -> Self {
        let cloth = felt(gpu);
        let blade = Coat { length: 0.11, width: 0.017, curl: 0.5, lean: 0.35, density: 680.0, seed: 11 };
        let (spots, corners, grows) = land();
        let grass = gpu.coat(&blade, &blade.roots(&spots, &corners, &grows));
        let (swell, joins) = sea();
        let petals = flower();
        Self {
            ground: gpu.mesh(&spots, &corners),
            grass,
            sea: gpu.mesh(&swell, &joins),
            cloth,
            water: water(gpu),
            props: Props::new(gpu, cloth, &THINGS, height),
            flowers: gpu.mesh(&vertices(&petals), &petals.index),
            bed: bed(),
        }
    }

    pub fn draw(&self, scene: &mut Scene, time: f32) {
        let still = Instance::new(Mat4::IDENTITY, [1.0; 4]);
        scene.figure(furry(self.ground, self.cloth, self.grass, still));
        self.props.draw(scene);
        scene.draw(self.flowers, self.cloth, &self.bed);
        scene.draw(self.sea, self.water, &[still]);
        let hearth = Vec3::new(FIRE.x, height(FIRE) + 0.12, FIRE.y);
        scene.emitter(Emitter { size: [0.16, 0.12, 0.02], ..Emitter::fire(5, hearth, time) });
        let flicker = 1.0 + 0.10 * (time * 11.0).sin() + 0.07 * (time * 17.3 + 1.0).sin();
        scene.point_light(PointLight {
            position: hearth + Vec3::Y * 0.45,
            colour: [2.6 * flicker, 1.1 * flicker, 0.3 * flicker],
            radius: 3.2,
        });
    }
}
