use engine_app::Gpu;
use engine_render::{Coat, CoatId, Instance, Mat4, MaterialId, MeshId, Scene, Vec2, Vec3};
use stage::land::smooth;
use stage::props::{Props, byte, chance, felt, furry, pool, vertices, water};
use stage::shapes::flower;

use crate::colours::{Colours, dyed, mixed};
use crate::ground::{POND, THINGS, height};
use crate::quilt::{Family, HUES, Hue, Patch, Sheet, patches};
use crate::thread::Thread;
use crate::turned::{pill, spool, stitch};

const RINGS: [f32; 8] = [0.0, 1.0, 1.8, 2.5, 3.1, 3.7, 4.4, 5.6];
const YARN: [f32; 3] = [0.17, 0.60, 0.08];
const STITCH: [f32; 3] = [0.92, 0.86, 0.70];
const DULL: [f32; 3] = [0.52, 0.51, 0.49];
const APART: f32 = 0.34;

struct Bit {
    place: Mat4,
    patch: usize,
}

pub(crate) struct Field {
    cloth: MaterialId,
    water: MaterialId,
    near: Vec<(MeshId, Option<CoatId>)>,
    far: Vec<(MeshId, Hue)>,
    pond: MeshId,
    faded: Props,
    props: Props,
    stitch: MeshId,
    stitches: Vec<Bit>,
    flower: MeshId,
    flowers: Vec<Bit>,
    yarn: MeshId,
    spool: MeshId,
}

fn laid(from: Vec3, to: Vec3, thick: f32, longer: f32) -> Mat4 {
    let along = (to - from).normalize_or(Vec3::Y);
    let aside = (Vec3::Y - along * along.y).try_normalize().unwrap_or(Vec3::X);
    let long = from.distance(to) + longer;
    Mat4::from_cols(
        (aside * thick).extend(0.0),
        (along * long).extend(0.0),
        (aside.cross(along) * thick).extend(0.0),
        ((from + to) * 0.5).extend(1.0),
    )
}

fn drained(colour: [u8; 4]) -> [u8; 4] {
    let [r, g, b, clear] = colour;
    let light = 0.10 + 0.0020 * (0.3 * f32::from(r) + 0.6 * f32::from(g) + 0.1 * f32::from(b));
    [byte(light * 1.02), byte(light), byte(light * 0.98), clear]
}

fn ground(at: Vec2, over: f32) -> Vec3 {
    Vec3::new(at.x, height(at) + over, at.y)
}

fn sewn(patch: &Patch, number: usize) -> Vec<Bit> {
    let mut all = Vec::new();
    for (from, to) in patch.sides() {
        let (way, long) = ((to - from).normalize_or_zero(), from.distance(to));
        let mut far = APART * 0.5;
        while far < long {
            let across = (way.perp() + way * 0.35).normalize_or_zero() * 0.12;
            let at = from + way * far;
            let place = laid(ground(at - across, -0.028), ground(at + across, -0.028), 0.017, 0.05);
            all.push(Bit { place, patch: number });
            far += APART;
        }
    }
    all
}

fn picked(patch: &Patch, number: usize) -> Vec<Bit> {
    let seed = patch.middle();
    let many = if patch.hue.family == Family::Green { 0_u8..5 } else { 0..0 };
    let each = many.map(|step| {
        let [x, z, turn, size] = [0.0, 3.3, 6.1, 9.7].map(|by| chance(seed.x + seed.y * 3.1 + by + f32::from(step)));
        let at = patch.place(0.15 + 0.7 * x, 0.15 + 0.7 * z);
        let place = Mat4::from_translation(ground(at, -0.02)) * Mat4::from_rotation_y(turn * 6.0);
        (at, place * Mat4::from_scale(Vec3::splat(0.9 + size * 0.7)))
    });
    let clear = |at: Vec2| THINGS.iter().all(|thing| at.distance(thing.at) > 0.9 * thing.size) && height(at) > 0.2;
    each.filter(|(at, _)| clear(*at)).map(|(_, place)| Bit { place, patch: number }).collect()
}

fn patch_on(gpu: &mut Gpu, patch: &Patch) -> (MeshId, Option<CoatId>) {
    let mut sheet = Sheet::default();
    sheet.add(patch, true);
    let coat = (patch.hue.family == Family::Green).then(|| {
        let blade = Coat { length: 0.12, width: 0.018, curl: 0.5, lean: 0.35, density: 560.0, seed: 11 };
        let grows: Vec<f32> = sheet.inside.iter().map(|inside| smooth(0.10, 0.34, *inside)).collect();
        let dry = sheet.spots.iter().zip(grows).map(|(spot, grows)| {
            let [_, high, _] = spot.at;
            grows * smooth(0.05, 0.3, high)
        });
        gpu.coat(&blade, &blade.roots(&sheet.spots, &sheet.corners, &dry.collect::<Vec<_>>()))
    });
    (gpu.mesh(&sheet.spots, &sheet.corners), coat)
}

fn hills(gpu: &mut Gpu) -> Vec<(MeshId, Hue)> {
    let outer: Vec<Patch> = patches().filter(|(_, near)| !near).map(|(patch, _)| patch).collect();
    let one = |hue: Hue| {
        let mut sheet = Sheet::default();
        outer.iter().filter(|patch| patch.hue == hue).for_each(|patch| sheet.add(patch, false));
        (gpu.mesh(&sheet.spots, &sheet.corners), hue)
    };
    HUES.map(one).into()
}

impl Field {
    pub(crate) fn new(gpu: &mut Gpu, near: &[Patch]) -> Self {
        let cloth = felt(gpu);
        let (swell, joins) = pool(POND, &RINGS, height);
        let (stitch, yarn, spool, petals) = (stitch(), pill(8), spool(), flower());
        Self {
            cloth,
            water: water(gpu, [0.42, 0.44, 0.44], [0.16, 0.17, 0.18]),
            near: near.iter().map(|patch| patch_on(gpu, patch)).collect(),
            far: hills(gpu),
            pond: gpu.mesh(&swell, &joins),
            faded: Props::new(gpu, cloth, &THINGS, height, drained),
            props: Props::new(gpu, cloth, &THINGS, height, |colour| colour),
            stitch: gpu.mesh(&stitch.0, &stitch.1),
            stitches: near.iter().zip(0..).flat_map(|(patch, number)| sewn(patch, number)).collect(),
            flower: gpu.mesh(&vertices(&petals), &petals.index),
            flowers: near.iter().zip(0..).flat_map(|(patch, number)| picked(patch, number)).collect(),
            yarn: gpu.mesh(&yarn.0, &yarn.1),
            spool: gpu.mesh(&spool.0, &spool.1),
        }
    }

    pub(crate) fn draw(&self, scene: &mut Scene, colours: &Colours) {
        for ((mesh, coat), number) in self.near.iter().zip(0..) {
            let at = Instance::new(Mat4::IDENTITY, colours.tint(number));
            match coat {
                Some(coat) => scene.figure(furry(*mesh, self.cloth, *coat, at)),
                None => scene.draw(*mesh, self.cloth, &[at]),
            }
        }
        for (mesh, hue) in &self.far {
            let [r, g, b] = dyed(*hue, 0.0);
            scene.draw(*mesh, self.cloth, &[Instance::new(Mat4::IDENTITY, [r, g, b, 1.0])]);
        }
        let stitches = self.stitches.iter().map(|bit| {
            let [r, g, b] = mixed(DULL, STITCH, colours.share(bit.patch));
            Instance::new(bit.place, [r, g, b, 1.0])
        });
        scene.draw(self.stitch, self.cloth, &stitches.collect::<Vec<_>>());
        let flowers = self.flowers.iter().filter_map(|bit| {
            let grown = colours.share(bit.patch);
            (grown > 0.01).then(|| Instance::new(bit.place * Mat4::from_scale(Vec3::splat(grown)), [1.0; 4]))
        });
        let flowers: Vec<Instance> = flowers.collect();
        if !flowers.is_empty() {
            scene.draw(self.flower, self.cloth, &flowers);
        }
        let turning = |at: Vec2| (colours.green_at(at) * 2.0, [0.72, 1.2, 0.66]);
        self.faded.draw(scene, |at| {
            let (share, to) = turning(at);
            (share < 1.0).then(|| mixed([1.0; 3], to, share))
        });
        self.props.draw(scene, |at| {
            let (share, _) = turning(at);
            (share >= 1.0).then(|| mixed([1.5; 3], [1.0; 3], share - 1.0))
        });
        scene.draw(self.pond, self.water, &[Instance::new(Mat4::IDENTITY, [1.0; 4])]);
    }

    pub(crate) fn wind(&self, scene: &mut Scene, thread: &Thread, time: f32) {
        let [r, g, b] = YARN;
        let yarn = [r, g, b, 1.0];
        let left = thread.left();
        let pieces = left.iter().zip(left.iter().skip(1));
        let pieces = pieces.map(|(from, to)| {
            let over = |far: f32| 0.085 + 0.025 * (far * 3.1).sin();
            Instance::new(laid(ground(from.at, over(from.far)), ground(to.at, over(to.far)), 0.045, 0.06), yarn)
        });
        let pieces: Vec<Instance> = pieces.collect();
        if !pieces.is_empty() {
            scene.draw(self.yarn, self.cloth, &pieces);
        }
        let share = thread.wound / thread.length().max(1.0);
        let hop = if thread.wound > 0.05 && !thread.done() { 0.0 } else { 0.09 * (time * 3.4).sin().abs() };
        let way = thread.way();
        let place = Mat4::from_translation(ground(thread.spool(), 0.29 + hop))
            * Mat4::from_rotation_y(way.x.atan2(way.y))
            * Mat4::from_rotation_x(thread.wound / 0.28)
            * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2);
        scene.draw(self.spool, self.cloth, &[Instance::new(place, [1.0; 4])]);
        let full = Vec3::new(0.115 + 0.13 * share, 0.30, 0.115 + 0.13 * share);
        scene.draw(self.yarn, self.cloth, &[Instance::new(place * Mat4::from_scale(full), yarn)]);
    }
}
