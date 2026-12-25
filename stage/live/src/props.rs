use engine_app::Gpu;
use engine_procgen::MeshData;
use engine_render::{
    Coat, CoatId, Emitter, Figure, Instance, Mat4, Material, MaterialId, MeshId, Scene, Stylised, Triplanar, Vec2,
    Vec3, Vertex, Water,
};
use plush_sewn::Fabric;

use crate::shapes::{leafy, mesh};
use crate::things::{Kind, Thing};

const AROUND: u16 = 96;

struct Group {
    mesh: MeshId,
    coat: Option<CoatId>,
    at: Vec<Instance>,
}

/// The trees, rocks and other things of a land, ready to draw.
pub struct Props {
    cloth: MaterialId,
    groups: Vec<Group>,
}

/// Felt that takes its colour from the mesh.
pub fn felt(gpu: &mut Gpu) -> MaterialId {
    let felt = Fabric::FELT.relief();
    let fibre = gpu.texture(&felt.rgba, felt.size);
    gpu.material(&Material {
        colour: [1.0; 3],
        sheen: [0.05; 3],
        roughness: 0.92,
        fuzz: 0.5,
        fibre,
        stylised: Stylised { wrap: Some(0.35), triplanar: Some(Triplanar { tiles: 1.6 }), ..Stylised::default() },
    })
}

/// Slow water in these colours, near the shore and far from it.
pub fn water(gpu: &mut Gpu, shallow: [f32; 3], deep: [f32; 3]) -> MaterialId {
    gpu.water(&Water { shallow, deep, foam: [0.92, 0.95, 0.94], wave_scale: 1.5, wave_speed: 0.55, clarity: 0.6 })
}

/// A share from 0 to 1 as a colour counts it.
#[must_use]
pub fn byte(share: f32) -> u8 {
    let steps = (share.clamp(0.0, 1.0) * 255.0).round();
    (0..=u8::MAX).find(|n| f32::from(*n) >= steps).unwrap_or(u8::MAX)
}

#[must_use]
pub fn vertices(mesh: &MeshData) -> Vec<Vertex> {
    let spots = mesh.at.iter().zip(&mesh.normal).zip(mesh.uv.iter().zip(&mesh.colour));
    let spot = |((at, normal), (uv, colour)): ((&Vec3, &Vec3), (&Vec2, &[u8; 4]))| Vertex {
        at: at.to_array(),
        normal: normal.to_array(),
        uv: uv.to_array(),
        colour: *colour,
    };
    spots.map(spot).collect()
}

fn group(
    gpu: &mut Gpu,
    things: &[Thing],
    kind: Kind,
    height: impl Fn(Vec2) -> f32,
    paint: impl Fn([u8; 4]) -> [u8; 4],
) -> Option<Group> {
    let own = things.iter().filter(|thing| thing.kind == kind);
    let at = own.map(|thing| {
        let sunk = if kind == Kind::Rock { 0.08 } else { 0.0 };
        let place = Vec3::new(thing.at.x, height(thing.at) - sunk, thing.at.y);
        let place = Mat4::from_translation(place) * Mat4::from_rotation_y(thing.turn);
        let shade = 0.88 + 0.24 * (thing.turn * 0.37).fract();
        Instance::new(place * Mat4::from_scale(Vec3::splat(thing.size)), [shade, shade, shade, 1.0])
    });
    let at: Vec<Instance> = at.collect();
    if at.is_empty() {
        return None;
    }
    let mut mesh = mesh(kind);
    let leaves: Vec<f32> = mesh.colour.iter().map(|colour| leafy(*colour)).collect();
    mesh.colour.iter_mut().for_each(|colour| *colour = paint(*colour));
    let spots = vertices(&mesh);
    let leaf = Coat { length: 0.085, width: 0.016, curl: 0.5, lean: 0.55, density: 1500.0, seed: 3 };
    let green = matches!(kind, Kind::Pine | Kind::Bush);
    let coat = green.then(|| gpu.coat(&leaf, &leaf.roots(&spots, &mesh.index, &leaves)));
    Some(Group { mesh: gpu.mesh(&spots, &mesh.index), coat, at })
}

impl Props {
    /// `height` says how high the ground is under each thing, and `paint` may change its colours.
    pub fn new(
        gpu: &mut Gpu,
        cloth: MaterialId,
        things: &[Thing],
        height: impl Fn(Vec2) -> f32,
        paint: impl Fn([u8; 4]) -> [u8; 4],
    ) -> Self {
        let kinds = [Kind::Pine, Kind::Bush, Kind::Rock, Kind::Log, Kind::Fire];
        let groups = kinds.into_iter().filter_map(|kind| group(gpu, things, kind, &height, &paint));
        Self { cloth, groups: groups.collect() }
    }

    /// Draws each thing with its colours multiplied by `tint` for its place, and leaves out those without one.
    pub fn draw(&self, scene: &mut Scene, tint: impl Fn(Vec2) -> Option<[f32; 3]>) {
        for group in &self.groups {
            let tinted = |one: &Instance| {
                let [r, g, b] = tint(Vec2::new(one.place.w_axis.x, one.place.w_axis.z))?;
                let [own_r, own_g, own_b, clear] = one.tint;
                Some(Instance { tint: [own_r * r, own_g * g, own_b * b, clear], ..*one })
            };
            let at: Vec<Instance> = group.at.iter().filter_map(tinted).collect();
            if let Some(coat) = group.coat {
                for one in at {
                    scene.figure(furry(group.mesh, self.cloth, coat, one));
                }
            } else if !at.is_empty() {
                scene.draw(group.mesh, self.cloth, &at);
            }
        }
    }
}

/// The surface of still water at height 0: rings of corners around `middle`, clear where `height` is deep and white at the shore.
pub fn pool(middle: Vec2, rings: &[f32], height: impl Fn(Vec2) -> f32) -> (Vec<Vertex>, Vec<u32>) {
    let (mut spots, mut corners) = (Vec::new(), Vec::new());
    let wide = u32::from(AROUND) + 1;
    let last = rings.len().saturating_sub(1);
    for ((ring, far), at_ring) in (0_u32..).zip(rings).zip(0_usize..) {
        for step in 0..=AROUND {
            let at = middle + Vec2::from_angle(f32::from(step) / f32::from(AROUND) * std::f32::consts::TAU) * *far;
            let deep = height(at);
            let shallow = 1.0 + deep.min(0.0) * 1.5;
            let foam = if deep > -0.05 { 0.92 } else { shallow.clamp(0.0, 1.0) * 0.74 };
            let colour = [255, 255, 255, byte(foam)];
            spots.push(Vertex { at: [at.x, 0.0, at.y], normal: [0.0, 1.0, 0.0], uv: at.to_array(), colour });
            if step < AROUND && at_ring < last {
                let own = ring * wide + u32::from(step);
                corners.extend([own, own + 1, own + wide, own + 1, own + wide + 1, own + wide]);
            }
        }
    }
    (spots, corners)
}

/// A number from 0 to 1 that looks like chance and is the same every time.
#[must_use]
pub fn chance(of: f32) -> f32 {
    ((of * 12.989).sin() * 43_758.547).fract().abs()
}

/// A still mesh with fibres on it.
#[must_use]
pub fn furry(mesh: MeshId, material: MaterialId, coat: CoatId, at: Instance) -> Figure {
    Figure { mesh, material, at, palette: Vec::new(), coat: Some(coat) }
}

pub(crate) fn splash(scene: &mut Scene, at: Vec3, strong: f32, time: f32) {
    if strong < 0.02 {
        return;
    }
    let froth = |share: f32| [0.92, 0.97, 0.97, share * strong];
    scene.emitter(Emitter {
        seed: 9,
        at: Vec3::new(at.x, -0.26, at.z),
        time,
        count: 90,
        life: 0.8,
        scatter: 0.36,
        velocity: Vec3::Y * 0.05,
        spread: 0.10,
        colour: [froth(0.0), froth(0.6), froth(0.0)],
        size: [0.03, 0.06, 0.10],
        lit: 1.0,
        soft: 0.04,
        ..Emitter::default()
    });
}
