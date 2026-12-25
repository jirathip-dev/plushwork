use engine_render::{Vec2, Vec3};
use stage::land::{Land, smooth};
use stage::things::{Kind, Thing, thing};

pub(crate) const REACH: f32 = 17.0;
pub(crate) const START: Vec2 = Vec2::new(-0.75, 6.0);
pub(crate) const POND: Vec2 = Vec2::new(8.4, -3.6);
pub(crate) const POND_WIDE: f32 = 4.2;
const HILL: Vec2 = Vec2::new(-6.2, -5.6);
const ROCKS: Vec2 = Vec2::new(-8.6, 6.8);
const POND_DEEP: f32 = -1.05;

pub(crate) const THINGS: [Thing; 26] = [
    thing(Kind::Pine, -9.6, -2.4, 0.4, 1.2),
    thing(Kind::Pine, -10.9, -4.8, 2.0, 0.95),
    thing(Kind::Pine, -9.2, -8.9, 1.1, 1.3),
    thing(Kind::Pine, -2.9, -13.6, 3.1, 1.15),
    thing(Kind::Pine, 0.4, -14.8, 5.0, 0.9),
    thing(Kind::Pine, 5.4, -11.9, 0.9, 1.25),
    thing(Kind::Pine, 13.9, -7.4, 2.3, 1.1),
    thing(Kind::Pine, 14.8, -0.8, 4.1, 0.95),
    thing(Kind::Pine, 11.2, 7.6, 0.2, 1.2),
    thing(Kind::Pine, 5.2, 12.8, 1.7, 1.0),
    thing(Kind::Pine, -4.4, 13.4, 3.6, 1.15),
    thing(Kind::Pine, -14.2, 2.4, 2.8, 1.05),
    thing(Kind::Bush, -3.6, 1.9, 0.2, 0.9),
    thing(Kind::Bush, 3.9, 1.2, 1.9, 0.8),
    thing(Kind::Bush, 4.4, -8.9, 4.0, 1.0),
    thing(Kind::Bush, -7.9, -11.0, 2.6, 1.0),
    thing(Kind::Bush, 9.6, 3.8, 1.2, 1.05),
    thing(Kind::Bush, 1.9, 10.4, 5.1, 0.95),
    thing(Kind::Bush, -11.9, -0.4, 3.3, 0.8),
    thing(Kind::Rock, -8.3, 5.6, 0.5, 1.5),
    thing(Kind::Rock, -9.9, 6.9, 2.2, 1.9),
    thing(Kind::Rock, -7.6, 7.9, 1.3, 1.2),
    thing(Kind::Rock, -10.2, 8.6, 3.3, 1.3),
    thing(Kind::Rock, 12.7, -3.1, 4.4, 1.0),
    thing(Kind::Rock, 5.0, -6.4, 2.9, 0.8),
    thing(Kind::Log, 4.6, 5.9, 2.3, 1.0),
];

fn mound(at: Vec2, middle: Vec2, wide: f32, high: f32) -> f32 {
    high * (1.0 - smooth(0.0, wide, at.distance(middle)))
}

pub(crate) fn height(at: Vec2) -> f32 {
    let far = at.length();
    let way = at.y.atan2(at.x);
    let swell = 0.24 * (at.x * 0.42 + 0.5).sin() * (at.y * 0.37).cos() + 0.11 * (at.x * 0.9 + at.y * 0.6).sin();
    let rim = 4.2 + 1.7 * (way * 3.0 + 1.0).sin() + 1.1 * (way * 7.0 + far * 0.06).sin();
    let land = 0.8 + swell + mound(at, HILL, 7.4, 2.5) + mound(at, ROCKS, 4.5, 0.9) + rim * smooth(14.5, 36.0, far);
    let sunk = smooth(POND_WIDE + 1.3, POND_WIDE - 2.2, at.distance(POND));
    land + (POND_DEEP - land) * sunk
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Meadow;

impl Land for Meadow {
    fn height(&self, at: Vec2) -> f32 {
        height(at)
    }

    fn near(&self, at: Vec2) -> bool {
        at.length() < REACH
    }

    fn kept(&self, at: Vec2) -> Vec2 {
        at.clamp_length_max(REACH - 0.05)
    }

    fn solids(&self) -> impl Iterator<Item = (Vec2, f32)> {
        THINGS.iter().flat_map(Thing::solid)
    }

    fn hides(&self, at: Vec3) -> bool {
        THINGS.iter().any(|thing| thing.hides(at, height(thing.at)))
    }
}

#[cfg(test)]
mod tests {
    use stage::land::{STEEP, WADE};

    use super::*;

    #[test]
    fn only_the_pond_is_wet() {
        assert!(height(POND) < WADE * 8.0);
        for column in -40_i8..=40 {
            for row in -40_i8..=40 {
                let at = Vec2::new(f32::from(column), f32::from(row));
                assert!(height(at) > 0.2 || at.distance(POND) < POND_WIDE + 1.3, "{at}");
            }
        }
    }

    #[test]
    fn a_body_can_walk_everywhere() {
        for column in -34_i8..=34 {
            for row in -34_i8..=34 {
                let at = Vec2::new(f32::from(column), f32::from(row)) * 0.5;
                let ways = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y];
                assert!(ways.iter().all(|way| Meadow.climb(at, *way) < STEEP), "{at}");
            }
        }
    }

    #[test]
    fn everything_stands_on_dry_land() {
        for thing in THINGS {
            assert!(height(thing.at) > 0.2, "{thing:?}");
        }
    }
}
