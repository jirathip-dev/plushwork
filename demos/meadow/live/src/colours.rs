use engine_render::Vec2;
use stage::land::smooth;

use crate::quilt::{Family, Hue, Patch};

const TAKES: f32 = 0.9;
const FADED: [f32; 3] = [0.35, 0.345, 0.34];
const LEFT: f32 = 0.10;

struct Spot {
    at: Vec2,
    hue: Hue,
    wakes: f32,
}

pub(crate) struct Colours {
    spots: Vec<Spot>,
    time: f32,
}

pub(crate) fn mixed(from: [f32; 3], to: [f32; 3], share: f32) -> [f32; 3] {
    let mut each = from.iter().zip(to).map(|(from, to)| from + (to - from) * share);
    std::array::from_fn(|_| each.next().unwrap_or(0.0))
}

pub(crate) fn dyed(hue: Hue, share: f32) -> [f32; 3] {
    mixed(FADED, hue.dye, LEFT + (1.0 - LEFT) * share)
}

impl Colours {
    pub(crate) fn new<'a>(patches: impl Iterator<Item = &'a Patch>) -> Self {
        let spots = patches.map(|patch| Spot { at: patch.middle(), hue: patch.hue, wakes: f32::INFINITY });
        Self { spots: spots.collect(), time: 0.0 }
    }

    pub(crate) fn step(&mut self, dt: f32) -> usize {
        let before = self.time;
        self.time += dt;
        self.spots.iter().filter(|spot| spot.wakes > before && spot.wakes <= self.time).count()
    }

    pub(crate) fn wake(&mut self, family: Family, from: Vec2, within: f32, pace: f32) {
        for spot in self.spots.iter_mut().filter(|spot| spot.hue.family == family) {
            let far = spot.at.distance(from);
            if far < within {
                spot.wakes = spot.wakes.min(self.time + far / pace);
            }
        }
    }

    fn since(&self, spot: &Spot) -> f32 {
        (self.time - spot.wakes).max(0.0)
    }

    pub(crate) fn share(&self, patch: usize) -> f32 {
        self.spots.get(patch).map_or(0.0, |spot| smooth(0.0, TAKES, self.since(spot)))
    }

    pub(crate) fn tint(&self, patch: usize) -> [f32; 4] {
        let Some(spot) = self.spots.get(patch) else {
            return [1.0; 4];
        };
        let glow = 1.0 + 0.55 * (smooth(0.0, TAKES, self.since(spot)) - smooth(0.2, 2.4, self.since(spot)));
        let [r, g, b] = dyed(spot.hue, self.share(patch)).map(|part| part * glow);
        [r, g, b, 1.0]
    }

    pub(crate) fn green_at(&self, at: Vec2) -> f32 {
        let green = self.spots.iter().zip(0_usize..).filter(|(spot, _)| spot.hue.family == Family::Green);
        let near = green.min_by(|(one, _), (other, _)| one.at.distance(at).total_cmp(&other.at.distance(at)));
        near.map_or(0.0, |(_, patch)| self.share(patch))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quilt::patches;

    #[test]
    fn colour_spreads_outwards_and_only_in_its_own_family() {
        let near: Vec<Patch> = patches().filter(|(_, near)| *near).map(|(patch, _)| patch).collect();
        let mut colours = Colours::new(near.iter());
        colours.wake(Family::Green, Vec2::ZERO, 10.0, 5.0);
        let awake = |colours: &Colours| (0..near.len()).filter(|patch| colours.share(*patch) > 0.5).count();
        let (mut last, mut woke) = (0, 0);
        for _ in 0..4 {
            woke += colours.step(0.8);
            let now = awake(&colours);
            assert!(now >= last);
            last = now;
        }
        assert_eq!(woke, last);
        for (patch, at) in near.iter().zip(0..) {
            let green = patch.hue.family == Family::Green;
            assert_eq!(colours.share(at) > 0.5, green && patch.middle().length() < 10.0, "{patch:?}");
        }
    }
}
