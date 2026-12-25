use engine_procgen::{Bake, MeshData, Sdf};
use engine_render::{Vec2, Vec3};

use super::things::{Kind, SEAT};

type Colour = [f32; 3];

const LEAF: Colour = [0.10, 0.27, 0.13];
const TIP: Colour = [0.22, 0.44, 0.16];
const BARK: Colour = [0.24, 0.13, 0.07];
const CUT: Colour = [0.66, 0.46, 0.26];
const STONE: Colour = [0.36, 0.35, 0.37];
const PALE: Colour = [0.55, 0.53, 0.52];
const ASH: Colour = [0.05, 0.045, 0.045];
const FAR: f32 = 100.0;

struct Solid<D, C> {
    distance: D,
    colour: C,
}

impl<D: Fn(Vec3) -> f32, C: Fn(Vec3) -> Colour> Sdf for Solid<D, C> {
    fn distance(&self, p: Vec3) -> f32 {
        (self.distance)(p)
    }

    fn colour(&self, p: Vec3) -> [f32; 4] {
        let [r, g, b] = (self.colour)(p);
        [r, g, b, 1.0]
    }
}

fn mixed(a: Colour, b: Colour, t: f32) -> Colour {
    Vec3::from(a).lerp(Vec3::from(b), t.clamp(0.0, 1.0)).to_array()
}

fn joined(a: f32, b: f32, soft: f32) -> f32 {
    let part = (0.5 + 0.5 * (b - a) / soft).clamp(0.0, 1.0);
    b + (a - b) * part - soft * part * (1.0 - part)
}

fn ball(p: Vec3, size: Vec3) -> f32 {
    let (near, far) = ((p / size).length(), (p / (size * size)).length());
    near * (near - 1.0) / far.max(1e-4)
}

fn bar(p: Vec3, from: Vec3, to: Vec3, round: f32) -> f32 {
    let along = to - from;
    let part = ((p - from).dot(along) / along.length_squared()).clamp(0.0, 1.0);
    (p - from - along * part).length() - round
}

fn cone(p: Vec3, wide: f32, high: f32, round: f32) -> f32 {
    let out = Vec2::new(p.x, p.z).length();
    let slope = Vec2::new(high, wide).normalize();
    let side = Vec2::new(out, p.y - high).dot(slope);
    side.max(-p.y) - round
}

fn bake(field: &impl Sdf, half: Vec3, high: f32, cell: f32) -> MeshData {
    let low = Vec3::new(-half.x, -0.3, -half.z);
    let high = Vec3::new(half.x, high, half.z);
    let bake = Bake { low, high, cell, crevice: 0.22 };
    bake.mesh(field).unwrap_or_default()
}

fn pine() -> MeshData {
    let layers = [(0.62, 0.86, 1.05), (1.18, 0.68, 0.95), (1.70, 0.48, 0.86)];
    let distance = move |p: Vec3| {
        let ripple = 0.035 * (p.z.atan2(p.x) * 7.0 + p.y * 2.0).sin();
        let leaves =
            layers.iter().map(|(at, wide, high)| cone(p - Vec3::Y * *at, *wide - 0.1, *high - 0.1, 0.1) + ripple);
        let leaves = leaves.fold(FAR, |all, one| joined(all, one, 0.05));
        leaves.min(bar(p, Vec3::Y * -0.1, Vec3::Y * 0.9, 0.13))
    };
    let colour = |p: Vec3| {
        let out = Vec2::new(p.x, p.z).length();
        if p.y < 0.62 && out < 0.17 { BARK } else { mixed(LEAF, TIP, (p.y - 0.5) * 0.45) }
    };
    bake(&Solid { distance, colour }, Vec3::splat(1.0), 2.7, 0.065)
}

fn bush() -> MeshData {
    let lumps = [
        (Vec3::new(0.0, 0.30, 0.0), Vec3::new(0.44, 0.40, 0.42)),
        (Vec3::new(0.32, 0.20, 0.12), Vec3::new(0.30, 0.27, 0.29)),
        (Vec3::new(-0.29, 0.22, 0.16), Vec3::new(0.31, 0.28, 0.30)),
        (Vec3::new(0.04, 0.21, -0.30), Vec3::new(0.32, 0.27, 0.27)),
    ];
    let distance = move |p: Vec3| {
        let each = lumps.iter().map(|(at, size)| ball(p - *at, *size));
        each.fold(FAR, |all, one| joined(all, one, 0.06))
    };
    let colour = |p: Vec3| mixed(LEAF, TIP, p.y * 1.5);
    bake(&Solid { distance, colour }, Vec3::splat(0.75), 0.85, 0.05)
}

fn rock() -> MeshData {
    let distance = |p: Vec3| {
        let whole = ball(p - Vec3::Y * 0.18, Vec3::new(0.56, 0.42, 0.46));
        let faces = [
            (Vec3::new(0.7, 0.6, 0.2), 0.42),
            (Vec3::new(-0.5, 0.8, 0.4), 0.38),
            (Vec3::new(-0.6, 0.2, -0.7), 0.36),
            (Vec3::new(0.3, 0.4, 0.9), 0.38),
        ];
        faces.iter().fold(whole, |all, (way, far)| -joined(-all, *far - p.dot(way.normalize()), 0.05))
    };
    let colour = |p: Vec3| mixed(STONE, PALE, p.y * 1.6 + 0.12 * (p.x * 19.0).sin());
    bake(&Solid { distance, colour }, Vec3::splat(0.75), 0.75, 0.05)
}

fn log() -> MeshData {
    let round = SEAT * 0.5;
    let distance = move |p: Vec3| {
        let p = p - Vec3::Y * round;
        let ridge = 0.012 * (p.z.atan2(p.y) * 9.0).sin();
        let trunk = Vec2::new(p.y, p.z).length() - round + 0.03 + ridge;
        let whole = trunk.max(p.x.abs() - 0.86) - 0.03;
        let twig = bar(p, Vec3::new(0.42, 0.1, 0.05), Vec3::new(0.52, 0.3, 0.12), 0.045);
        joined(whole, twig, 0.04)
    };
    let colour = move |p: Vec3| {
        let from = Vec2::new(p.y - round, p.z).length();
        let ring = 0.5 + 0.5 * (from * 90.0).sin();
        if p.x.abs() > 0.865 { mixed(CUT, BARK, ring * 0.35) } else { BARK }
    };
    bake(&Solid { distance, colour }, Vec3::new(1.1, 1.0, 0.45), 0.7, 0.04)
}

fn fire() -> MeshData {
    let ring = |step: u8| {
        let way = Vec2::from_angle(f32::from(step) * std::f32::consts::TAU / 8.0);
        Vec3::new(way.x, 0.0, way.y)
    };
    let stones = move |p: Vec3| {
        let each = (0..8).map(|step| ball(p - ring(step) * 0.42 - Vec3::Y * 0.05, Vec3::new(0.15, 0.12, 0.15)));
        each.fold(f32::INFINITY, f32::min)
    };
    let sticks = move |p: Vec3| {
        let each = [0, 3, 5]
            .map(|step| bar(p, ring(step) * 0.28 + Vec3::Y * 0.02, ring(step) * -0.12 + Vec3::Y * 0.36, 0.045));
        each.into_iter().fold(f32::INFINITY, f32::min)
    };
    let distance = move |p: Vec3| stones(p).min(sticks(p));
    let colour = move |p: Vec3| {
        if stones(p) < sticks(p) { mixed(STONE, PALE, p.y * 4.0) } else { mixed(ASH, BARK, p.y * 2.2) }
    };
    bake(&Solid { distance, colour }, Vec3::splat(0.75), 0.6, 0.035)
}

/// One flower about a hand high, with white petals to be tinted.
pub fn flower() -> MeshData {
    let petals = move |p: Vec3| {
        let each = (0_u8..5).map(|step| {
            let way = Vec2::from_angle(f32::from(step) * std::f32::consts::TAU / 5.0);
            ball(p - Vec3::new(way.x * 0.05, 0.17, way.y * 0.05), Vec3::new(0.042, 0.022, 0.042))
        });
        each.fold(f32::INFINITY, f32::min)
    };
    let distance = move |p: Vec3| {
        let stem = bar(p, Vec3::Y * -0.05, Vec3::Y * 0.16, 0.012);
        petals(p).min(stem).min(ball(p - Vec3::Y * 0.185, Vec3::splat(0.028)))
    };
    let colour = |p: Vec3| {
        let out = Vec2::new(p.x, p.z).length();
        if out > 0.024 && p.y > 0.14 {
            [1.0; 3]
        } else if p.y > 0.15 {
            [0.9, 0.6, 0.1]
        } else {
            TIP
        }
    };
    bake(&Solid { distance, colour }, Vec3::splat(0.12), 0.24, 0.016)
}

pub fn mesh(kind: Kind) -> MeshData {
    match kind {
        Kind::Pine => pine(),
        Kind::Bush => bush(),
        Kind::Rock => rock(),
        Kind::Log => log(),
        Kind::Fire => fire(),
    }
}

/// How long leaves grow at a vertex, 0 to 1: only on what is green.
pub fn leafy(colour: [u8; 4]) -> f32 {
    let [r, g, b, _] = colour;
    if g > r && g > b { 1.0 } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shape_bakes_whole_and_small() {
        let kinds = [Kind::Pine, Kind::Bush, Kind::Rock, Kind::Log, Kind::Fire];
        let sizes: Vec<_> = kinds.map(mesh).into_iter().chain([flower()]).map(|mesh| mesh.index.len() / 3).collect();
        assert!(sizes.iter().all(|triangles| (200..12_000).contains(triangles)), "{sizes:?}");
    }

    #[test]
    fn a_seat_is_as_high_as_it_says() {
        let top = log().at.iter().filter(|at| at.x.abs() < 0.3).map(|at| at.y).fold(0.0, f32::max);
        assert!((top - SEAT).abs() < 0.03, "{top}");
    }
}
