use engine_render::Vec2;
use stage::things::{Kind, Thing, thing};

pub(crate) const FIRE: Vec2 = Vec2::new(2.3, -1.5);
pub(crate) const LOG: Vec2 = Vec2::new(3.5, -2.7);
pub(crate) const SEAT_FACES: f32 = -0.78;

pub(crate) const THINGS: [Thing; 17] = [
    thing(Kind::Fire, FIRE.x, FIRE.y, 0.3, 1.0),
    thing(Kind::Log, LOG.x, LOG.y, SEAT_FACES, 1.0),
    thing(Kind::Pine, -1.4, -6.2, 0.4, 1.15),
    thing(Kind::Pine, 0.9, -7.0, 2.0, 0.9),
    thing(Kind::Pine, 5.9, -4.0, 1.1, 1.05),
    thing(Kind::Pine, -7.2, 1.2, 3.1, 0.95),
    thing(Kind::Pine, 6.6, 1.0, 5.0, 0.8),
    thing(Kind::Pine, -5.6, -4.3, 0.9, 0.62),
    thing(Kind::Bush, 3.1, -5.6, 0.2, 1.0),
    thing(Kind::Bush, -6.1, 3.2, 1.9, 0.85),
    thing(Kind::Bush, 5.6, 3.1, 4.0, 0.9),
    thing(Kind::Bush, -0.4, -4.9, 2.6, 0.7),
    thing(Kind::Rock, -2.0, 5.9, 0.5, 1.0),
    thing(Kind::Rock, -2.9, 6.3, 2.2, 0.6),
    thing(Kind::Rock, 7.4, -1.5, 1.3, 0.85),
    thing(Kind::Rock, 3.4, 5.4, 3.3, 0.7),
    thing(Kind::Rock, -7.6, -1.6, 4.4, 0.8),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::island::ground::height;
    use stage::land::WADE;

    #[test]
    fn everything_stands_on_dry_land_and_nothing_where_a_toy_is_made() {
        for thing in THINGS {
            assert!(height(thing.at) > WADE, "{thing:?}");
            for (at, round) in thing.solid() {
                assert!(at.length() > round + 1.3, "{thing:?}");
            }
        }
    }
}
