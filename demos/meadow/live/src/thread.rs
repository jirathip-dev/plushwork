use engine_render::Vec2;

const STEP: f32 = 0.12;
const REACH: f32 = 1.9;
const EAGER: f32 = 2.8;
const FASTEST: f32 = 4.0;

pub(crate) const GREEN: [Vec2; 8] = [
    Vec2::new(0.5, 3.0),
    Vec2::new(-1.6, 0.0),
    Vec2::new(-3.6, -2.8),
    Vec2::new(-6.2, -5.8),
    Vec2::new(-5.0, -9.2),
    Vec2::new(-1.2, -10.4),
    Vec2::new(2.2, -8.2),
    Vec2::new(1.4, -4.6),
];

#[derive(Clone, Copy, Debug)]
pub(crate) struct Mark {
    pub far: f32,
    pub at: Vec2,
}

pub(crate) struct Thread {
    marks: Vec<Mark>,
    pub wound: f32,
    speed: f32,
}

fn curve(points: &[Vec2; 4], share: f32) -> Vec2 {
    let [before, from, to, after] = *points;
    let (one, two, three) = (share, share * share, share * share * share);
    0.5 * (2.0 * from
        + (to - before) * one
        + (2.0 * before - 5.0 * from + 4.0 * to - after) * two
        + (3.0 * from - before - 3.0 * to + after) * three)
}

fn traced(points: &[Vec2]) -> Vec<Vec2> {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return Vec::new();
    };
    let ends: Vec<Vec2> = [*first].into_iter().chain(points.iter().copied()).chain([*last]).collect();
    let spans = ends.windows(4).filter_map(|span| <&[Vec2; 4]>::try_from(span).ok());
    spans.flat_map(|span| (0_u8..60).map(|step| curve(span, f32::from(step) / 60.0))).chain([*last]).collect()
}

impl Thread {
    pub(crate) fn new(points: &[Vec2]) -> Self {
        let line = traced(points);
        let (mut marks, mut far, mut next) = (Vec::new(), 0.0, 0.0);
        for (from, to) in line.iter().zip(line.iter().skip(1)) {
            far += from.distance(*to);
            if far >= next {
                let aside = (*to - *from).normalize_or_zero().perp();
                marks.push(Mark { far, at: *to + aside * 0.16 * (far * 2.3).sin() });
                next += STEP;
            }
        }
        Self { marks, wound: 0.0, speed: 0.0 }
    }

    pub(crate) fn length(&self) -> f32 {
        self.marks.last().map_or(0.0, |mark| mark.far)
    }

    pub(crate) fn left(&self) -> &[Mark] {
        let from = self.marks.partition_point(|mark| mark.far < self.wound);
        self.marks.get(from..).unwrap_or_default()
    }

    pub(crate) fn spool(&self) -> Vec2 {
        self.left().first().or(self.marks.last()).map_or(Vec2::ZERO, |mark| mark.at)
    }

    pub(crate) fn way(&self) -> Vec2 {
        let ahead = self.left().get(3).or(self.marks.last()).map_or(Vec2::ZERO, |mark| mark.at);
        (ahead - self.spool()).normalize_or(Vec2::NEG_Y)
    }

    pub(crate) fn done(&self) -> bool {
        self.wound >= self.length()
    }

    pub(crate) fn step(&mut self, who: Vec2, dt: f32) {
        let gap = who.distance(self.spool());
        let wanted = ((REACH - gap) * EAGER).clamp(0.0, FASTEST);
        self.speed += (wanted - self.speed) * (1.0 - (-8.0 * dt).exp());
        self.wound = (self.wound + self.speed * dt).min(self.length());
    }
}

#[cfg(test)]
mod tests {
    use stage::land::Land;

    use super::*;
    use crate::ground::{Meadow, START, THINGS};

    #[test]
    fn the_thread_lies_on_dry_open_ground() {
        let thread = Thread::new(&GREEN);
        assert!((18.0..32.0).contains(&thread.length()), "{}", thread.length());
        for mark in thread.left() {
            assert!(Meadow.height(mark.at) > 0.1, "{mark:?}");
            for (middle, round) in THINGS.iter().flat_map(stage::things::Thing::solid) {
                assert!(mark.at.distance(middle) > round + 0.4, "{mark:?}");
            }
        }
    }

    #[test]
    fn at_the_start_nobody_stands_before_the_spool() {
        let eye = START + Vec2::Y * 3.2;
        let to = Thread::new(&GREEN).spool() - eye;
        assert!((0.12..0.2).contains(&to.x.atan2(-to.y).abs()), "{to}");
    }

    #[test]
    fn it_waits_for_somebody_and_winds_up_for_who_follows() {
        let mut thread = Thread::new(&GREEN);
        (0..600).for_each(|_| thread.step(START, 1.0 / 60.0));
        assert!(thread.wound < 0.01);
        let (mut who, mut time) = (START, 0.0);
        while !thread.done() && time < 60.0 {
            let to = thread.spool() - who;
            who += to.normalize_or_zero() * (0.9_f32 / 60.0).min(to.length());
            thread.step(who, 1.0 / 60.0);
            time += 1.0 / 60.0;
        }
        assert!(thread.done() && time > 10.0, "{time}");
    }
}
