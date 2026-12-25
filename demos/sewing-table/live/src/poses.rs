use plush_pose::{Activity, Expression, Face, Idle, Look, Reaction, activity_pose};
use plush_sewn::toy::{airborne, seated, swimming};
use plushspec::{PlushRigPose, blend};

use crate::island::things::SEAT;
use crate::play::{Doing, Pace, Player, tumbled, waved};
use crate::tailor::Worn;

const FLOAT: f32 = 0.62;
const RAISED: [f32; 2] = [-158.0, 32.0];

/// How much of each move shows now, each 0 to 1, so that one fades into the next.
#[derive(Clone, Copy, Debug, Default)]
pub struct Motion {
    walk: f32,
    run: f32,
    air: f32,
    sit: f32,
    seat: f32,
    swim: f32,
    ahead: f32,
    stroke: f32,
    face: Face,
}

pub fn pace(worn: &Worn) -> Pace {
    Pace { walk: worn.stride.step * 3.3, run: worn.stride.leap() * 3.5, float: worn.sewn.eye_height() * FLOAT }
}

fn mood(player: &Player) -> Expression {
    match player.doing {
        Doing::Air { top } if top - player.at.y > 0.5 => Expression::Strain,
        Doing::Air { .. } => Expression::Alert,
        Doing::Tumble { time } if tumbled(time).0 < 2 => Expression::Strain,
        Doing::Tumble { .. } => Expression::Tired,
        Doing::Wave { .. } | Doing::Sit { .. } | Doing::Swim => Expression::Happy,
        Doing::Stand if player.speed > 1.0 => Expression::Happy,
        Doing::Stand => Expression::Neutral,
    }
}

impl Motion {
    pub fn step(&mut self, player: &Player, pace: Pace, dt: f32) {
        let ease = |now: &mut f32, to: f32, rate: f32| *now += (to - *now) * (1.0 - (-rate * dt).exp());
        let is = |yes: bool| if yes { 1.0 } else { 0.0 };
        let slow = pace.walk * 1.15;
        let run = ((player.speed - slow) / (pace.run - slow).max(0.1)).clamp(0.0, 1.0);
        let moves = (player.speed / pace.walk).clamp(0.0, 1.0) * is(player.doing == Doing::Stand);
        ease(&mut self.walk, moves * (1.0 - run), 14.0);
        ease(&mut self.run, moves * run, 14.0);
        ease(&mut self.air, is(matches!(player.doing, Doing::Air { .. })), 16.0);
        ease(&mut self.sit, is(matches!(player.doing, Doing::Sit { .. })), 7.0);
        ease(&mut self.swim, is(player.doing == Doing::Swim), 6.0);
        ease(&mut self.ahead, (player.speed / pace.stroke(false)).clamp(0.0, 1.0), 5.0);
        self.stroke = (self.stroke + dt * (0.55 + 0.5 * self.ahead)).fract();
        if let Doing::Sit { log } = player.doing {
            self.seat = if log { SEAT } else { 0.0 };
        }
        self.face = self.face.toward(mood(player).face(), 1.0 - (-9.0 * dt).exp());
    }

    /// How strongly it paddles, from 0, on land, to 1, and how far up the swell lifts it.
    pub fn afloat(&self, time: f32) -> (f32, f32) {
        (self.swim * (0.45 + 0.55 * self.ahead), self.swim * 0.018 * (time * 2.1).sin())
    }

    pub fn pose(&self, worn: &Worn, player: &Player, time: f32) -> (PlushRigPose, Look) {
        let (shape, stride) = (&worn.shape, &worn.stride);
        let mut pose = activity_pose(Activity::Idle, Expression::Neutral, (time * 0.22).fract());
        pose = stride.pose(&pose, player.walked, self.walk);
        pose = stride.run(&pose, player.walked, self.run);
        pose = airborne(shape, &pose, player.rising / 3.0, self.air);
        pose = swimming(shape, &pose, [self.stroke, self.ahead], self.swim);
        if self.sit > 0.004 {
            pose = blend(&pose, &seated(shape, &pose, self.seat), self.sit);
        }
        match player.doing {
            Doing::Tumble { time } => {
                let (part, through) = tumbled(time);
                let react = [Reaction::Knockdown, Reaction::Downed, Reaction::GetUp];
                let react = react.get(usize::from(part)).copied().unwrap_or(Reaction::GetUp);
                pose = react.sample(shape, &pose, through);
            }
            Doing::Wave { time } => greet(&mut pose, waved(time)),
            _ => {}
        }
        let look = Look { face: self.face, idle: Idle::sample(time, 0.3), ..Look::default() };
        (pose, look)
    }
}

fn greet(pose: &mut PlushRigPose, through: f32) {
    let up = (through.min(1.0 - through) * 6.0).clamp(0.0, 1.0);
    let up = up * up * (3.0 - 2.0 * up);
    let beat = (through * std::f32::consts::TAU * 3.5).sin();
    let mix = |from: f32, to: f32| from + (to - from) * up;
    let [fore, side] = pose.arm_r;
    let [high, wide] = RAISED;
    pose.arm_r = [mix(fore, high), mix(side, wide + 9.0 * beat)];
    pose.elbow_r = mix(pose.elbow_r, 24.0 + 20.0 * beat);
    pose.head[2] = mix(pose.head[2], 5.0);
}

#[cfg(test)]
mod tests {
    use plush_sewn::{Baking, Outfit};

    use super::*;
    use crate::stock::TOYS;

    #[test]
    fn every_toy_floats_with_its_eyes_dry_where_the_sea_is_deep_enough() {
        for (name, pattern) in TOYS {
            let mut baking = Baking::new(&pattern(), &Outfit::default());
            while baking.step() {}
            let sewn = baking.finish();
            let sunk = sewn.eye_height() * FLOAT;
            assert!(sunk > 0.3 && sunk < sewn.eye_height() - 0.2, "{name} floats {sunk} deep");
            assert!(sunk < 1.1, "{name} would stand on the bottom");
        }
    }
}
