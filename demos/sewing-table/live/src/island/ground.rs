use engine_render::{Vec2, Vec3};

const LEDGE: Vec2 = Vec2::new(-4.4, -3.4);
const LEDGE_WIDE: f32 = 2.3;
const LEDGE_HIGH: f32 = 1.35;
const CLIFF: f32 = 0.35;
const RAMP: f32 = 3.0;
const RAMP_WAY: Vec2 = Vec2::new(0.94, 0.34);
/// The steepest slope a body walks up or down.
pub const STEEP: f32 = 1.1;
/// Ankle deep. A body sits or tumbles only on ground above this.
pub const WADE: f32 = -0.10;
pub const REACH: f32 = 14.0;
const OFFSHORE: f32 = 3.6;

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn inland(at: Vec2) -> f32 {
    let way = at.y.atan2(at.x);
    let shore = 9.2 + 0.7 * (way * 3.0 + 0.6).sin() + 0.4 * (way * 5.0 + 2.1).sin();
    shore - at.length()
}

/// Whether a body may be here: on the island or in the water near it.
pub fn near(at: Vec2) -> bool {
    inland(at) > -OFFSHORE
}

/// The place itself, or the nearest one on the way back to the island that `near` allows.
pub fn kept(at: Vec2) -> Vec2 {
    let over = -OFFSHORE - inland(at);
    if over < 0.0 { at } else { at - at.normalize_or_zero() * (over + 0.05) }
}

fn raised(at: Vec2) -> f32 {
    let from = at - LEDGE;
    let along = from.normalize_or_zero().dot(RAMP_WAY);
    let soft = CLIFF + (RAMP - CLIFF) * smooth(0.72, 0.93, along);
    LEDGE_HIGH * (1.0 - smooth(LEDGE_WIDE, LEDGE_WIDE + soft, from.length()))
}

/// The ground's height over the sea.
pub fn height(at: Vec2) -> f32 {
    let inland = inland(at);
    let beach = -1.2 + 1.62 * smooth(-3.0, 2.4, inland);
    let land = smooth(0.8, 4.0, inland);
    let swell = 0.14 * (at.x * 0.55 + 1.0).sin() * (at.y * 0.47).cos() + 0.10;
    beach + land * (swell + raised(at))
}

/// Which way is up, and how much the ground climbs a metre.
pub fn normal(at: Vec2) -> Vec3 {
    let by = 0.06;
    let rise = |to: Vec2| (height(at + to) - height(at - to)) / (2.0 * by);
    Vec3::new(-rise(Vec2::X * by), 1.0, -rise(Vec2::Y * by)).normalize()
}

/// How steeply the ground climbs from `at` towards `way`, a unit vector.
pub fn climb(at: Vec2, way: Vec2) -> f32 {
    let by = 0.12;
    (height(at + way * by) - height(at)) / by
}

/// What covers a place: how much grass, sand and bare rock there is, each 0 to 1.
pub fn cover(at: Vec2) -> [f32; 3] {
    let rock = smooth(0.90, 0.72, normal(at).y);
    let ragged = 0.35 * (at.x * 2.3).sin() * (at.y * 2.9 + 0.7).cos();
    let grass = smooth(1.3, 2.3, inland(at) + ragged);
    [grass * (1.0 - rock), (1.0 - grass) * (1.0 - rock), rock]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn around() -> impl Iterator<Item = Vec2> {
        (0_u8..72).map(|step| Vec2::from_angle(f32::from(step) * 5.0_f32.to_radians()))
    }

    #[test]
    fn the_sea_is_all_around_and_the_middle_is_dry() {
        assert!(height(Vec2::ZERO) > 0.3);
        for way in around() {
            assert!(height(way * REACH) < WADE * 4.0, "{way}");
        }
    }

    #[test]
    fn the_ledge_has_a_ramp_to_walk_up_and_a_cliff_to_fall_from() {
        let top = height(LEDGE);
        let foot = height(LEDGE + RAMP_WAY.normalize() * 6.2);
        assert!(top - foot > 1.0);
        let steepest = |way: Vec2| {
            let steps = (0_u8..60).map(|step| -climb(LEDGE + way * (f32::from(step) * 0.1), way));
            steps.fold(0.0, f32::max)
        };
        assert!(steepest(RAMP_WAY.normalize()) < STEEP * 0.8);
        assert!(steepest(Vec2::Y) > STEEP * 1.5);
    }

    #[test]
    fn cover_shares_add_up() {
        for way in around() {
            for far in [0.0, 3.0, 6.0, 8.0, 9.0, 12.0] {
                let sum: f32 = cover(way * far).iter().sum();
                assert!((sum - 1.0).abs() < 1e-4);
            }
        }
    }
}
