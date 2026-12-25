use engine_render::{Vec2, Vec3};

/// Something on the ground that a body walks round.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub kind: Kind,
    pub at: Vec2,
    pub turn: f32,
    pub size: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Pine,
    Bush,
    Rock,
    Log,
    Fire,
}

#[must_use]
pub const fn thing(kind: Kind, x: f32, z: f32, turn: f32, size: f32) -> Thing {
    Thing { kind, at: Vec2::new(x, z), turn, size }
}

/// How high the log's seat is.
pub const SEAT: f32 = 0.34;

impl Thing {
    /// The circles nobody walks into: where, and how wide.
    pub fn solid(&self) -> impl Iterator<Item = (Vec2, f32)> {
        let (ends, round): (&[f32], f32) = match self.kind {
            Kind::Pine => (&[0.0], 0.26),
            Kind::Bush => (&[0.0], 0.46),
            Kind::Log => (&[-0.7, -0.35, 0.0, 0.35, 0.7], 0.24),
            Kind::Rock | Kind::Fire => (&[0.0], 0.52),
        };
        let along = Vec2::new(self.turn.cos(), -self.turn.sin());
        let (at, size) = (self.at, self.size);
        ends.iter().map(move |end| (at + along * *end * size, round * size))
    }

    /// Whether it would stand between the camera and a body, seen from the ground height `foot` it stands on.
    #[must_use]
    pub fn hides(&self, at: Vec3, foot: f32) -> bool {
        let over = Vec2::new(at.x, at.z);
        at.y < foot + 0.6 * self.size && self.solid().any(|(middle, round)| over.distance(middle) < round)
    }
}
