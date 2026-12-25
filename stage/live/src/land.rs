use engine_render::{Vec2, Vec3};

/// The steepest slope a body walks up or down.
pub const STEEP: f32 = 1.1;
/// Ankle deep. A body sits or tumbles only on ground above this.
pub const WADE: f32 = -0.10;

/// Something to sit on: where, which way whoever sits there looks, and how high it is.
#[derive(Clone, Copy, Debug)]
pub struct Seat {
    pub at: Vec2,
    pub faces: f32,
    pub high: f32,
}

/// The place a demo happens in, around the origin: the ground's height over the water, whether a body may be somewhere, the nearest place it may be, the circles nobody walks into, and whether something hides a body from the camera there.
pub trait Land {
    fn height(&self, at: Vec2) -> f32;

    fn near(&self, at: Vec2) -> bool;

    fn kept(&self, at: Vec2) -> Vec2;

    fn solids(&self) -> impl Iterator<Item = (Vec2, f32)>;

    fn hides(&self, at: Vec3) -> bool;

    fn seat(&self) -> Option<Seat> {
        None
    }

    fn normal(&self, at: Vec2) -> Vec3 {
        let by = 0.06;
        let rise = |to: Vec2| (self.height(at + to) - self.height(at - to)) / (2.0 * by);
        Vec3::new(-rise(Vec2::X * by), 1.0, -rise(Vec2::Y * by)).normalize()
    }

    fn climb(&self, at: Vec2, way: Vec2) -> f32 {
        let by = 0.12;
        (self.height(at + way * by) - self.height(at)) / by
    }
}

/// Goes from 0 at `from` to 1 at `to`, slowly at both ends.
#[must_use]
pub fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Level ground without an end, for tests.
#[cfg(test)]
pub struct Flat;

#[cfg(test)]
impl Land for Flat {
    fn height(&self, _: Vec2) -> f32 {
        0.5
    }

    fn near(&self, _: Vec2) -> bool {
        true
    }

    fn kept(&self, at: Vec2) -> Vec2 {
        at
    }

    fn solids(&self) -> impl Iterator<Item = (Vec2, f32)> {
        std::iter::empty()
    }

    fn hides(&self, _: Vec3) -> bool {
        false
    }
}
