use engine_app::Gpu;
use engine_render::{Scene, Vec2};
use stage::actor::{Actor, Order};
use stage::land::Land;
use stage::play::{Act, Doing, Player, Wish, flat, outside};

use crate::sound::Sound;
use crate::talk::ring;

const CAST: [(&str, &str, u32); 3] =
    [("velvet", "shaggy", 0x00e8_b23a), ("wide", "corduroy", 0x00b8_323a), ("winged", "felt", 0x00e5_9aa5)];
const PLACES: [Vec2; 3] = [Vec2::new(-1.25, 1.5), Vec2::new(1.3, 1.3), Vec2::new(0.6, 2.8)];
const LEAD: f32 = 0.9;
const FIRST: f32 = 1.3;
const GREETS: f32 = 2.4;
const NEXT: f32 = 1.7;
const THINKS: f32 = 0.45;
const CROWDED: f32 = 1.1;
const HASTE: f32 = 3.0;
const PAST: f32 = 1.2;
const DRY: f32 = 0.2;

struct Wild {
    actor: Actor,
    number: u32,
    here: bool,
    think: f32,
    waving: bool,
}

pub(crate) struct Flock {
    all: Vec<Wild>,
    from: Option<Vec2>,
    time: f32,
}

fn order((toy, fabric, dye): (&str, &str, u32)) -> Order {
    Order { toy: toy.into(), outfit: "bare".into(), fabric: fabric.into(), dye: Some(dye) }
}

pub(crate) fn beside(leader: &Player, number: u32) -> Vec2 {
    let place = usize::try_from(number).ok().and_then(|number| PLACES.get(number)).copied().unwrap_or(Vec2::Y);
    let (sin, cos) = leader.facing.sin_cos();
    let (ahead, aside) = (Vec2::new(sin, cos), Vec2::new(cos, -sin));
    flat(leader.at) + aside * place.x + ahead * (place.y + leader.speed * LEAD)
}

pub(crate) fn wish(me: &Player, leader: &Player, number: u32) -> Wish {
    let (own, spot) = (flat(me.at), beside(leader, number));
    let from = own - flat(leader.at);
    if from.length() < CROWDED {
        return Wish { goal: Some(own + from.normalize_or(Vec2::X) * CROWDED), ..Wish::default() };
    }
    let far = own.distance(spot);
    let behind = from.dot(Vec2::new(leader.facing.sin(), leader.facing.cos())) < 0.0;
    let restless = far > if leader.speed > 0.3 || behind { 0.5 } else { 1.4 };
    Wish { goal: restless.then_some(spot), ..Wish::default() }
}

pub(crate) fn watched(leader: &Player, eye: Vec2) -> Vec2 {
    let at = flat(leader.at);
    at + (eye - at).clamp_length_max(PAST)
}

fn popping(land: &impl Land, leader: &Player, number: u32, spool: Vec2) -> Vec2 {
    let spot = outside(land, beside(leader, number));
    if land.near(spot) && land.height(spot) > DRY { spot } else { spool }
}

fn towards(from: Vec2, to: Vec2) -> f32 {
    (to.x - from.x).atan2(to.y - from.y)
}

impl Wild {
    fn step(&mut self, land: &impl Land, leader: &Player, watch: Vec2, dt: f32) {
        let waving = matches!(leader.doing, Doing::Wave { .. });
        self.think -= dt * if leader.speed > 0.3 { HASTE } else { 1.0 };
        let mut wanted = Wish::default();
        if waving && !self.waving {
            wanted.act = Some(Act::Wave);
            ring(Sound::Voice(self.number));
        } else if self.think < 0.0 && !matches!(self.actor.player.doing, Doing::Wave { .. }) {
            self.think = THINKS;
            wanted = wish(&self.actor.player, leader, self.number);
        }
        self.waving = waving;
        wanted.watch = Some(watch);
        self.actor.step(land, &wanted, dt);
    }
}

impl Flock {
    pub(crate) fn new(land: &impl Land) -> Self {
        let one = |number| Wild {
            actor: Actor::new(land, Vec2::ZERO, 0.0),
            number,
            here: false,
            think: GREETS,
            waving: false,
        };
        Self { all: (0..3).map(one).collect(), from: None, time: 0.0 }
    }

    pub(crate) fn come(&mut self, spool: Vec2) {
        self.from.get_or_insert(spool);
    }

    pub(crate) fn count(&self) -> u32 {
        u32::try_from(self.all.iter().filter(|wild| wild.here).count()).unwrap_or(0)
    }

    pub(crate) fn sew(&mut self, gpu: &mut Gpu) -> bool {
        let Some(next) = self.all.iter_mut().find(|wild| wild.actor.tailor.worn.is_none()) else {
            return false;
        };
        let wanted = usize::try_from(next.number).ok().and_then(|number| CAST.get(number)).copied().map(order);
        next.actor.sew(wanted.filter(|_| !next.actor.tailor.busy()).as_ref(), gpu);
        true
    }

    fn greet(&mut self, land: &impl Land, leader: &Player, watch: Vec2) {
        let Some(spool) = self.from else {
            return;
        };
        let (count, turn) = (self.count(), f32::from(u16::try_from(self.count()).unwrap_or(0)));
        let due = self.time > FIRST + NEXT * turn;
        if let Some(next) = self.all.iter_mut().find(|wild| wild.number == count && due) {
            next.here = true;
            let at = popping(land, leader, count, spool + Vec2::from_angle(turn * 2.1 + 0.6) * 1.3);
            next.actor.appear(land, at, towards(at, watch));
            ring(Sound::Voice(count));
        }
    }

    pub(crate) fn step(&mut self, land: &impl Land, leader: &Player, eye: Vec2, dt: f32) {
        let watch = watched(leader, eye);
        self.time += if self.from.is_some() { dt } else { 0.0 };
        self.greet(land, leader, watch);
        for wild in self.all.iter_mut().filter(|wild| wild.here) {
            wild.step(land, leader, watch, dt);
        }
    }

    pub(crate) fn draw(&self, scene: &mut Scene) {
        self.all.iter().filter(|wild| wild.here).for_each(|wild| wild.actor.draw(scene));
    }
}

#[cfg(test)]
mod tests {
    use stage::play::Pace;

    use super::*;
    use crate::ground::{Meadow, START};

    #[test]
    fn everyone_keeps_up_without_crowding() {
        let (dt, pace) = (1.0 / 60.0, Pace { walk: 0.8, run: 1.7, float: 0.5 });
        let mut leader = Player::new(&Meadow, START, 0.0);
        let mut wild: Vec<Player> =
            (0_u8..3).map(|n| Player::new(&Meadow, START + Vec2::new(f32::from(n) * 1.5 - 1.5, 3.0), 0.0)).collect();
        for step in 0_u16..1800 {
            let stick = Vec2::from_angle(f32::from(step) / 400.0) * if step < 1200 { 1.0 } else { 0.0 };
            leader.step(&Meadow, &Wish { stick, hurry: step > 600, ..Wish::default() }, pace, dt);
            for (me, number) in wild.iter_mut().zip(0..) {
                let wanted = if step % 27 == 0 { wish(me, &leader, number) } else { Wish::default() };
                me.step(&Meadow, &wanted, pace, dt);
            }
        }
        for me in &wild {
            let gap = flat(me.at).distance(flat(leader.at));
            assert!((0.8..4.5).contains(&gap), "{gap}");
        }
    }

    #[test]
    fn friends_look_at_whoever_they_walk_with() {
        let (dt, pace) = (1.0 / 60.0, Pace { walk: 0.8, run: 1.7, float: 0.5 });
        let mut leader = Player::new(&Meadow, Vec2::new(0.0, 12.0), std::f32::consts::PI);
        let mut wild = [0_u32, 1, 2].map(|number| Player::new(&Meadow, beside(&leader, number), 0.0));
        let (mut backs, mut steps) = (0_u32, 0_u32);
        for step in 0_u16..720 {
            leader.step(&Meadow, &Wish { stick: Vec2::NEG_Y, ..Wish::default() }, pace, dt);
            let watch = watched(&leader, flat(leader.at) + Vec2::Y * 3.2);
            for (me, number) in wild.iter_mut().zip(0..) {
                let wanted = if step % 9 == 0 { wish(me, &leader, number) } else { Wish::default() };
                me.step(&Meadow, &Wish { watch: Some(watch), ..wanted }, pace, dt);
                let off = stage::play::turned(me.facing, towards(flat(me.at), watch)).abs();
                (backs, steps) = (backs + u32::from(step > 30 && off > 0.3), steps + 1);
            }
        }
        assert_eq!((backs, steps), (0, 2160));
        for me in &wild {
            assert!(me.at.z < leader.at.z && me.walked < -2.0, "{} {}", me.at, me.walked);
        }
    }

    #[test]
    fn a_friend_pops_up_before_somebody_who_walked_on_but_never_in_the_pond() {
        use crate::ground::{POND, POND_WIDE};
        let mut leader = Player::new(&Meadow, START, std::f32::consts::PI);
        leader.speed = 0.8;
        assert!(popping(&Meadow, &leader, 0, Vec2::ZERO).y < START.y - 1.0);
        let wet = Player::new(&Meadow, POND + Vec2::Y * POND_WIDE, std::f32::consts::PI);
        assert_eq!(popping(&Meadow, &wet, 2, Vec2::ZERO), Vec2::ZERO);
    }
}
