use engine_render::{Vec2, Vec3};

use crate::land::{Land, STEEP, Seat, WADE};

const ROUND: f32 = 0.30;
const GRAVITY: f32 = 10.5;
const LEAP: f32 = 3.3;
const SHOVE: f32 = 1.3;
const HARD: f32 = 0.85;
const NEAR_SEAT: f32 = 5.0;
const PATIENCE: f32 = 0.8;
const TUMBLE: [f32; 3] = [0.75, 0.6, 1.1];
const WAVE: f32 = 1.9;

/// How fast one build moves, in metres a second, and how deep the water is that it floats in.
#[derive(Clone, Copy, Debug)]
pub struct Pace {
    pub walk: f32,
    pub run: f32,
    pub float: f32,
}

impl Pace {
    pub(crate) fn stroke(self, hurry: bool) -> f32 {
        if hurry { self.run * 0.6 } else { self.walk * 0.85 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Jump,
    Wave,
    Sit,
}

/// What the visitor wants this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wish {
    /// The way to go over the ground, x and z, no longer than 1.
    pub stick: Vec2,
    pub hurry: bool,
    pub goal: Option<Vec2>,
    pub act: Option<Act>,
    /// What to keep looking at on foot, whichever way it walks.
    pub watch: Option<Vec2>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    Stand,
    Air { top: f32 },
    Tumble { time: f32 },
    Wave { time: f32 },
    Sit { seat: bool },
    Swim,
}

#[derive(Clone, Copy, Debug)]
struct Goal {
    at: Vec2,
    sit: bool,
    best: f32,
    waited: f32,
}

/// One body on the land: where it is and what it is doing.
#[derive(Clone, Copy, Debug)]
pub struct Player {
    pub at: Vec3,
    pub facing: f32,
    pub doing: Doing,
    /// How fast it goes over the ground, and how fast it rises.
    pub speed: f32,
    pub rising: f32,
    /// The way it has walked, in metres, for its steps to follow.
    pub walked: f32,
    goal: Option<Goal>,
}

#[must_use]
pub fn flat(at: Vec3) -> Vec2 {
    Vec2::new(at.x, at.z)
}

pub(crate) fn ahead(turn: f32) -> Vec2 {
    Vec2::new(turn.sin(), turn.cos())
}

pub(crate) fn share(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}

/// The shortest way from one turn to another.
#[must_use]
pub fn turned(from: f32, to: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (to - from + PI).rem_euclid(TAU) - PI
}

/// The place itself, or the nearest one that is not inside something.
pub fn outside(land: &impl Land, mut at: Vec2) -> Vec2 {
    for (middle, round) in land.solids() {
        let round = round + ROUND;
        let from = at - middle;
        if from.length() < round {
            at = middle + from.normalize_or(Vec2::Y) * round;
        }
    }
    at
}

fn around(land: &impl Land, at: Vec2, way: Vec2, left: f32) -> Vec2 {
    let mut out = way;
    for (middle, round) in land.solids() {
        let round = round + ROUND;
        let to = middle - at;
        let fore = to.dot(way);
        let aside = to - way * fore;
        let near = round + 0.12;
        if fore > 0.0 && fore < left.min(1.6) && aside.length() < near {
            let away = -aside.normalize_or(way.perp());
            out += away * (1.6 - fore) * (1.0 - aside.length() / near * 0.5);
        }
    }
    out.normalize_or(way)
}

fn open(land: &impl Land, at: Vec2, way: Vec2) -> bool {
    land.climb(at, way) < STEEP && land.near(at + way * 0.12)
}

fn passable(land: &impl Land, at: Vec2, way: Vec2) -> Vec2 {
    if open(land, at, way) {
        return way;
    }
    let slope = land.normal(at + way * 0.06);
    let down = if land.near(at + way * 0.12) { Vec2::new(slope.x, slope.z) } else { -at };
    let up = down.normalize_or_zero();
    let along = way - up * way.dot(up);
    if along.length() > 0.15 && open(land, at, along.normalize()) { along } else { Vec2::ZERO }
}

impl Player {
    pub fn new(land: &impl Land, at: Vec2, facing: f32) -> Self {
        Self {
            at: Vec3::new(at.x, land.height(at), at.y),
            facing,
            doing: Doing::Stand,
            speed: 0.0,
            rising: 0.0,
            walked: 0.0,
            goal: None,
        }
    }

    pub fn step(&mut self, land: &impl Land, wish: &Wish, pace: Pace, dt: f32) {
        self.hear(land, wish);
        match self.doing {
            Doing::Stand | Doing::Swim => self.walk(land, wish, pace, dt),
            Doing::Air { top } => self.fly(land, wish, top, pace.float, dt),
            Doing::Tumble { time } => self.tumble(land, time + dt, dt),
            Doing::Wave { time } if time < WAVE => {
                self.speed *= 1.0 - share(12.0, dt);
                self.doing = Doing::Wave { time: time + dt };
            }
            Doing::Wave { .. } => self.doing = Doing::Stand,
            Doing::Sit { seat } => self.sit(land, seat, dt),
        }
    }

    fn hear(&mut self, land: &impl Land, wish: &Wish) {
        if matches!(self.doing, Doing::Air { .. } | Doing::Tumble { .. }) {
            return;
        }
        let moved = wish.stick.length() > 0.1;
        if moved {
            self.goal = None;
        }
        if let Some(at) = wish.goal {
            let seat = land.seat().filter(|seat| at.distance(seat.at) < 0.75);
            self.aim(land, at, seat);
        }
        if self.doing == Doing::Swim {
            return;
        }
        if moved || wish.goal.is_some() {
            self.doing = Doing::Stand;
        }
        let seat = land.seat().filter(|seat| flat(self.at).distance(seat.at) < NEAR_SEAT);
        match wish.act {
            Some(Act::Jump) => {
                self.rising = LEAP;
                self.doing = Doing::Air { top: self.at.y };
            }
            Some(Act::Wave) => {
                self.goal = None;
                self.doing = Doing::Wave { time: 0.0 };
            }
            Some(Act::Sit) if matches!(self.doing, Doing::Sit { .. }) => self.doing = Doing::Stand,
            Some(Act::Sit) if seat.is_some() => self.aim(land, flat(self.at), seat),
            Some(Act::Sit) if self.at.y < WADE => {}
            Some(Act::Sit) => {
                self.goal = None;
                self.doing = Doing::Sit { seat: false };
            }
            None => {}
        }
    }

    fn aim(&mut self, land: &impl Land, at: Vec2, seat: Option<Seat>) {
        let there = |seat: Seat| seat.at + ahead(seat.faces) * 0.62;
        let at = seat.map_or_else(|| outside(land, land.kept(at)), there);
        self.goal = Some(Goal { at, sit: seat.is_some(), best: f32::INFINITY, waited: 0.0 });
    }

    fn sought(&mut self, land: &impl Land, dt: f32) -> Option<(Vec2, bool)> {
        let mut goal = self.goal.take()?;
        let to = goal.at - flat(self.at);
        let left = to.length();
        if left < 0.08 {
            if goal.sit {
                self.doing = Doing::Sit { seat: true };
            }
            return None;
        }
        goal.waited += dt;
        if left < goal.best - 0.05 {
            (goal.best, goal.waited) = (left, 0.0);
        }
        if goal.waited > PATIENCE {
            return None;
        }
        self.goal = Some(goal);
        let way = around(land, flat(self.at), to / left, left);
        Some((way * (left / 0.35).clamp(0.35, 1.0), left > 1.6))
    }

    fn walk(&mut self, land: &impl Land, wish: &Wish, pace: Pace, dt: f32) {
        let stick = wish.stick.clamp_length_max(1.0);
        let (way, hurry) = if stick.length() > 0.1 {
            (stick, wish.hurry)
        } else {
            self.sought(land, dt).unwrap_or((Vec2::ZERO, false))
        };
        let afloat = self.doing == Doing::Swim;
        let wet = (-self.at.y / pace.float).clamp(0.0, 1.0);
        let on_foot = if hurry { pace.run } else { pace.walk } * (1.0 - 0.35 * wet);
        let free = way.try_normalize().map_or(Vec2::ZERO, |way| passable(land, flat(self.at), way));
        let wanted = if afloat { free.length() * pace.stroke(hurry) } else { way.length() * on_foot };
        self.speed += (wanted - self.speed) * share(if afloat { 3.0 } else { 9.0 }, dt);
        self.settle(land, pace.float);
        let watched = wish.watch.filter(|_| !afloat).and_then(|at| (at - flat(self.at)).try_normalize());
        if let Some(faces) = watched.or(way.try_normalize()) {
            self.facing += turned(self.facing, faces.x.atan2(faces.y)) * share(if afloat { 4.5 } else { 11.0 }, dt);
        }
        if way == Vec2::ZERO {
            return;
        }
        let before = self.walked;
        self.go(land, free, pace.float, dt);
        if watched.is_some() && way.dot(ahead(self.facing)) < 0.0 {
            self.walked = 2.0 * before - self.walked;
        }
    }

    fn settle(&mut self, land: &impl Land, float: f32) {
        if !matches!(self.doing, Doing::Stand | Doing::Swim) {
            return;
        }
        let ground = land.height(flat(self.at));
        let deep = if self.doing == Doing::Swim { float * 0.94 } else { float };
        self.at.y = ground.max(-float);
        self.doing = if ground < -deep { Doing::Swim } else { Doing::Stand };
    }

    fn go(&mut self, land: &impl Land, way: Vec2, float: f32, dt: f32) {
        let from = flat(self.at);
        let to = outside(land, from + way * self.speed * dt);
        let to = if land.near(to) { to } else { from };
        self.walked += from.distance(to);
        let edge = land.climb(from, way) < -STEEP * 1.25;
        self.at = Vec3::new(to.x, self.at.y, to.y);
        if edge {
            self.speed = self.speed.max(SHOVE);
            self.rising = 0.0;
            self.goal = None;
            self.doing = Doing::Air { top: self.at.y };
        } else {
            self.settle(land, float);
        }
    }

    fn fly(&mut self, land: &impl Land, wish: &Wish, top: f32, float: f32, dt: f32) {
        let steer = wish.stick.clamp_length_max(1.0);
        let way = (ahead(self.facing) + steer * 0.4).normalize_or(ahead(self.facing));
        let from = flat(self.at);
        let to = outside(land, from + way * self.speed * dt);
        let clear = land.near(to) && land.height(to) < self.at.y + 0.12;
        let to = if clear { to } else { from };
        self.rising -= GRAVITY * dt;
        let high = self.at.y + self.rising * dt;
        let ground = land.height(to).max(-float);
        let top = top.max(high);
        self.at = Vec3::new(to.x, high.max(ground), to.y);
        self.doing = Doing::Air { top };
        if high > ground {
            return;
        }
        let down = land.normal(to);
        let down = Vec2::new(down.x, down.z);
        if land.climb(to, down.normalize_or_zero()) < -STEEP * 1.25 {
            self.speed = self.speed.max(SHOVE);
            self.facing += turned(self.facing, down.x.atan2(down.y)) * share(14.0, dt);
            return;
        }
        self.rising = 0.0;
        self.doing = match ground {
            _ if land.height(to) < -float => Doing::Swim,
            dry if dry > WADE && top - dry > HARD => Doing::Tumble { time: 0.0 },
            _ => Doing::Stand,
        };
    }

    fn tumble(&mut self, land: &impl Land, time: f32, dt: f32) {
        self.speed *= 1.0 - share(5.0, dt);
        let from = flat(self.at);
        let to = outside(land, from + passable(land, from, ahead(self.facing)) * self.speed * dt);
        if land.height(to) > WADE {
            self.at = Vec3::new(to.x, land.height(to), to.y);
        }
        self.doing = if time < TUMBLE.iter().sum() { Doing::Tumble { time } } else { Doing::Stand };
    }

    fn sit(&mut self, land: &impl Land, on_seat: bool, dt: f32) {
        self.speed = 0.0;
        if let Some(seat) = land.seat().filter(|_| on_seat) {
            let to = flat(self.at).lerp(seat.at + ahead(seat.faces) * 0.04, share(7.0, dt));
            self.facing += turned(self.facing, seat.faces) * share(8.0, dt);
            self.at = Vec3::new(to.x, land.height(to), to.y);
        }
    }

    pub(crate) fn sent(&self) -> bool {
        self.goal.is_some()
    }

    #[must_use]
    pub fn walking(&self) -> bool {
        matches!(self.doing, Doing::Stand | Doing::Swim) && (self.goal.is_some() || self.speed > 0.2)
    }
}

pub(crate) fn tumbled(time: f32) -> (u8, f32) {
    let [fall, lie, rise] = TUMBLE;
    if time < fall {
        (0, time / fall)
    } else if time < fall + lie {
        (1, (time - fall) / lie)
    } else {
        (2, ((time - fall - lie) / rise).min(1.0))
    }
}

pub(crate) fn waved(time: f32) -> f32 {
    time / WAVE
}
