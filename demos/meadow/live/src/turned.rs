use engine_render::{Vec2, Vec3, Vertex};
use stage::props::byte;

pub(crate) type Made = (Vec<Vertex>, Vec<u32>);

pub(crate) const PILL: [(f32, f32); 6] =
    [(0.0, -0.5), (0.7, -0.46), (1.0, -0.38), (1.0, 0.38), (0.7, 0.46), (0.0, 0.5)];
const STITCH: [(f32, f32); 7] =
    [(0.7, -0.5), (1.0, -0.42), (1.0, -0.22), (1.0, 0.0), (1.0, 0.22), (1.0, 0.42), (0.7, 0.5)];
pub(crate) const SPOOL: [(f32, f32); 9] = [
    (0.0, -0.20),
    (0.26, -0.20),
    (0.28, -0.17),
    (0.10, -0.12),
    (0.10, 0.12),
    (0.28, 0.17),
    (0.26, 0.20),
    (0.06, 0.20),
    (0.0, 0.17),
];
const WOOD: [f32; 3] = [0.62, 0.40, 0.20];

pub(crate) fn turned(profile: &[(f32, f32)], sides: u8, colour: [f32; 3]) -> Made {
    let (mut spots, mut corners) = (Vec::new(), Vec::new());
    let [r, g, b] = colour.map(byte);
    let round = u32::from(sides) + 1;
    for ((from, to), band) in profile.iter().zip(profile.iter().skip(1)).zip(0_u32..) {
        let slope = Vec2::new(to.1 - from.1, from.0 - to.0).normalize_or(Vec2::X);
        let first = band * round * 2;
        for (end, (out, high)) in (0_u32..).zip([from, to]) {
            for side in 0..=sides {
                let share = f32::from(side) / f32::from(sides);
                let way = Vec2::from_angle(share * std::f32::consts::TAU);
                spots.push(Vertex {
                    at: [way.x * out, *high, way.y * out],
                    normal: Vec3::new(way.x * slope.x, slope.y, way.y * slope.x).to_array(),
                    uv: [share, *high],
                    colour: [r, g, b, 255],
                });
                if end == 0 && side < sides {
                    let own = first + u32::from(side);
                    corners.extend([own, own + round, own + 1, own + 1, own + round, own + round + 1]);
                }
            }
        }
    }
    (spots, corners)
}

pub(crate) fn pill(sides: u8) -> Made {
    turned(&PILL, sides, [1.0; 3])
}

pub(crate) fn stitch() -> Made {
    let (mut spots, corners) = turned(&STITCH, 6, [1.0; 3]);
    for spot in &mut spots {
        let [up, along, aside] = spot.at;
        spot.at = [up - 9.0 * along * along, along, aside];
    }
    (spots, corners)
}

pub(crate) fn spool() -> Made {
    turned(&SPOOL, 20, WOOD)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_side_looks_outwards() {
        for (spots, corners) in [pill(6), spool()] {
            let (triangles, rest) = corners.as_chunks::<3>();
            assert_eq!(rest, [0_u32; 0]);
            for triangle in triangles {
                let own = triangle.map(|at| spots.get(usize::try_from(at).unwrap()).unwrap());
                let [first, second, third] = own.map(|spot| Vec3::from_array(spot.at));
                let faces = (second - first).cross(third - first);
                let says: Vec3 = own.iter().map(|spot| Vec3::from_array(spot.normal)).sum();
                assert!(faces.length() < 1e-6 || faces.dot(says) > 0.0);
            }
        }
    }
}
