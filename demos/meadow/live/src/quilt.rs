use engine_render::{Vec2, Vec3, Vertex};
use stage::land::smooth;
use stage::props::{byte, chance};

use crate::ground::{POND, height};

pub(crate) const PATCH: f32 = 2.4;
pub(crate) const NEAR: i16 = 8;
pub(crate) const FAR: i16 = 24;
const SEAM: f32 = 0.30;
const SUNK: f32 = 0.075;
const FINE: [f32; 14] = [0.0, 0.02, 0.05, 0.09, 0.15, 0.28, 0.42, 0.58, 0.72, 0.85, 0.91, 0.95, 0.98, 1.0];
const PLAIN: [f32; 5] = [0.0, 0.07, 0.5, 0.93, 1.0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Family {
    Green,
    Warm,
    Blue,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Hue {
    pub family: Family,
    pub dye: [f32; 3],
}

const fn hue(family: Family, dye: [f32; 3]) -> Hue {
    Hue { family, dye }
}

pub(crate) const HUES: [Hue; 9] = [
    hue(Family::Green, [0.15, 0.33, 0.06]),
    hue(Family::Green, [0.25, 0.42, 0.08]),
    hue(Family::Green, [0.10, 0.27, 0.10]),
    hue(Family::Green, [0.33, 0.43, 0.13]),
    hue(Family::Green, [0.18, 0.40, 0.14]),
    hue(Family::Warm, [0.82, 0.55, 0.13]),
    hue(Family::Warm, [0.74, 0.27, 0.28]),
    hue(Family::Blue, [0.18, 0.42, 0.62]),
    hue(Family::Blue, [0.38, 0.32, 0.62]),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Patch {
    column: i16,
    row: i16,
    pub hue: Hue,
}

fn luck(column: i16, row: i16, salt: f32) -> f32 {
    chance(f32::from(column) * 1.37 + f32::from(row) * 7.91 + salt)
}

fn corner(column: i16, row: i16) -> Vec2 {
    let loose = Vec2::new(luck(column, row, 0.31), luck(column, row, 5.77)) - 0.5;
    (Vec2::new(f32::from(column), f32::from(row)) + loose * 0.44) * PATCH
}

impl Patch {
    pub(crate) fn new(column: i16, row: i16) -> Self {
        let mut patch = Self { column, row, hue: HUES[0] };
        let wet = 1.0 - smooth(3.0, 9.0, patch.middle().distance(POND));
        let roll = luck(column, row, 11.3);
        let family = match roll {
            low if low < 0.08 + 0.42 * wet => Family::Blue,
            high if high > 0.80 => Family::Warm,
            _ => Family::Green,
        };
        let own = HUES.iter().filter(|hue| hue.family == family);
        let most = own.clone().zip(0_u8..).last().map_or(0, |(_, last)| last);
        let pick = luck(column, row, 23.9) * (f32::from(most) + 1.0);
        let found = own.zip(0_u8..).find(|(_, step)| f32::from(*step) + 1.0 > pick);
        patch.hue = found.map_or(patch.hue, |(hue, _)| *hue);
        patch
    }

    pub(crate) fn place(&self, across: f32, along: f32) -> Vec2 {
        let (column, row) = (self.column, self.row);
        let near = corner(column, row).lerp(corner(column + 1, row), across);
        let far = corner(column, row + 1).lerp(corner(column + 1, row + 1), across);
        near.lerp(far, along)
    }

    pub(crate) fn middle(&self) -> Vec2 {
        self.place(0.5, 0.5)
    }

    pub(crate) fn sides(&self) -> [(Vec2, Vec2); 2] {
        let from = corner(self.column, self.row);
        [(from, corner(self.column + 1, self.row)), (from, corner(self.column, self.row + 1))]
    }

    fn surface(&self, across: f32, along: f32) -> Vec3 {
        let at = self.place(across, along);
        Vec3::new(at.x, height(at) - SUNK * (1.0 - smooth(0.0, SEAM, edge(across, along))), at.y)
    }

    fn normal(&self, across: f32, along: f32) -> Vec3 {
        let by = |share: f32| ((share - 0.01).max(0.0), (share + 0.01).min(1.0));
        let ((left, right), (back, front)) = (by(across), by(along));
        let aside = self.surface(right, along) - self.surface(left, along);
        let ahead = self.surface(across, front) - self.surface(across, back);
        ahead.cross(aside).normalize_or(Vec3::Y)
    }
}

pub(crate) fn edge(across: f32, along: f32) -> f32 {
    across.min(1.0 - across).min(along).min(1.0 - along) * PATCH
}

#[derive(Default)]
pub(crate) struct Sheet {
    pub spots: Vec<Vertex>,
    pub corners: Vec<u32>,
    pub inside: Vec<f32>,
}

impl Sheet {
    pub(crate) fn add(&mut self, patch: &Patch, fine: bool) {
        let steps: &[f32] = if fine { &FINE } else { &PLAIN };
        let first = u32::try_from(self.spots.len()).unwrap_or(u32::MAX);
        let wide = u32::try_from(steps.len()).unwrap_or(0);
        for (row, along) in (0_u32..).zip(steps) {
            for (column, across) in (0_u32..).zip(steps) {
                let (at, inside) = (patch.surface(*across, *along), edge(*across, *along));
                let worn = 0.90 + 0.10 * (at.x * 1.9 + (at.z * 1.3).sin()).sin() * (at.z * 2.1).cos();
                let shade = byte(worn * (0.62 + 0.38 * smooth(0.0, 0.22, inside)));
                self.inside.push(inside);
                self.spots.push(Vertex {
                    at: at.to_array(),
                    normal: patch.normal(*across, *along).to_array(),
                    uv: [at.x, at.z],
                    colour: [shade, shade, shade, 255],
                });
                if row + 1 < wide && column + 1 < wide {
                    let own = first + row * wide + column;
                    self.corners.extend([own, own + wide, own + 1, own + 1, own + wide, own + wide + 1]);
                }
            }
        }
    }
}

pub(crate) fn patches() -> impl Iterator<Item = (Patch, bool)> {
    let all = (-FAR..FAR).flat_map(|column| (-FAR..FAR).map(move |row| Patch::new(column, row)));
    let near = f32::from(NEAR) * PATCH;
    all.map(move |patch| (patch, patch.middle().length() < near))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_share_a_side_without_a_gap() {
        let (one, right, below) = (Patch::new(2, -3), Patch::new(3, -3), Patch::new(2, -2));
        for along in FINE {
            assert!(one.surface(1.0, along).distance(right.surface(0.0, along)) < 1e-4);
            assert!(one.surface(along, 1.0).distance(below.surface(along, 0.0)) < 1e-4);
        }
    }

    #[test]
    fn green_leads_and_every_family_has_a_place() {
        let near: Vec<Patch> = patches().filter(|(_, near)| *near).map(|(patch, _)| patch).collect();
        let count = |family| near.iter().filter(|patch| patch.hue.family == family).count();
        let (green, warm, blue) = (count(Family::Green), count(Family::Warm), count(Family::Blue));
        assert!((150..300).contains(&near.len()), "{}", near.len());
        assert!(green > near.len() / 2 && warm > 15 && blue > 15, "{green} {warm} {blue}");
    }

    #[test]
    fn every_patch_faces_up() {
        for (patch, _) in patches().filter(|(_, near)| *near) {
            assert!(FINE.iter().all(|at| patch.normal(*at, 0.5).y > 0.4), "{patch:?}");
        }
    }
}
