use engine_render::Vec2;
use stage::land::{Land, WADE};
use stage::play::{Act, Doing, Pace, Player, Wish, flat, outside, turned};

use crate::island::ground::{Isle, height};
use crate::island::things::{FIRE, SEAT_FACES};

const DT: f32 = 1.0 / 60.0;
const PACE: Pace = Pace { walk: 0.9, run: 1.9, float: 0.4 };

fn started(at: Vec2) -> Player {
    Player::new(&Isle, at, 0.0)
}

fn run(player: &mut Player, wish: Wish, seconds: f32) -> Vec<Player> {
    let mut seen = Vec::new();
    let mut time = 0.0;
    let mut wish = wish;
    while time < seconds {
        player.step(&Isle, &wish, PACE, DT);
        (wish.goal, wish.act) = (None, None);
        seen.push(*player);
        time += DT;
    }
    seen
}

fn to(goal: Vec2) -> Wish {
    Wish { goal: Some(goal), ..Wish::default() }
}

fn does(act: Act) -> Wish {
    Wish { act: Some(act), ..Wish::default() }
}

fn sound(player: &Player) {
    let at = flat(player.at);
    assert!(player.at.is_finite() && player.facing.is_finite());
    assert!(player.at.y >= height(at) - 1e-3, "under the ground at {at}");
    assert!(Isle.near(at), "far out at sea at {at}");
    assert!(player.at.y >= -PACE.float - 1e-3, "sunk at {at}");
    if !matches!(player.doing, Doing::Sit { .. }) {
        for (middle, round) in Isle.solids() {
            assert!(at.distance(middle) > round + 0.1, "inside a thing at {at}");
        }
    }
}

#[test]
fn a_tap_is_walked_to_and_reached() {
    for goal in [Vec2::new(3.0, 3.0), Vec2::new(-3.0, 3.5), Vec2::new(0.5, -3.0)] {
        let mut player = started(Vec2::ZERO);
        run(&mut player, to(goal), 8.0).iter().for_each(sound);
        assert!(flat(player.at).distance(goal) < 0.12, "{goal}: {}", player.at);
        assert!(player.walked >= goal.length() * 0.95);
    }
}

#[test]
fn a_tap_behind_the_fire_is_reached_round_it() {
    let goal = FIRE * 2.0 - Vec2::new(0.2, 1.8);
    let mut player = started(Vec2::ZERO);
    run(&mut player, to(goal), 10.0).iter().for_each(sound);
    assert!(flat(player.at).distance(outside(&Isle, goal)) < 0.2, "{}", player.at);
}

#[test]
fn a_tap_out_at_sea_is_a_wade_a_swim_and_treading_water_near_the_island() {
    let mut player = started(Vec2::ZERO);
    let seen = run(&mut player, to(Vec2::new(1.0, 19.0)), 30.0);
    seen.iter().for_each(sound);
    let wading = seen.iter().position(|one| one.at.y < WADE).unwrap();
    let afloat = seen.iter().position(|one| one.doing == Doing::Swim).unwrap();
    assert!(wading < afloat);
    assert!(seen.windows(2).all(|two| (two[0].at.y - two[1].at.y).abs() < 0.05), "a jolt on the way in");
    assert_eq!(player.doing, Doing::Swim);
    assert!(!player.walking() && player.speed < 0.05, "{}", player.speed);
    assert!((player.at.y + PACE.float).abs() < 1e-3);
}

#[test]
fn a_swimmer_walks_out_on_the_beach_and_only_then_jumps_waves_or_sits() {
    let mut player = started(Vec2::ZERO);
    run(&mut player, to(Vec2::new(1.0, 19.0)), 30.0);
    for act in [Act::Jump, Act::Wave, Act::Sit] {
        run(&mut player, does(act), 0.5);
        assert_eq!(player.doing, Doing::Swim, "{act:?}");
    }
    run(&mut player, to(Vec2::new(0.5, 4.0)), 20.0).iter().for_each(sound);
    assert_eq!(player.doing, Doing::Stand);
    assert!(player.at.y > 0.0);
    run(&mut player, does(Act::Wave), 0.5);
    assert!(matches!(player.doing, Doing::Wave { .. }));
}

#[test]
fn swimming_straight_out_stops_at_the_limit() {
    for step in 0_u8..12 {
        let out = Vec2::from_angle(f32::from(step) * 0.52);
        let mut player = started(Isle.kept(out * 20.0));
        let wish = Wish { stick: out, hurry: true, ..Wish::default() };
        run(&mut player, wish, 6.0).iter().for_each(sound);
        assert_eq!(player.doing, Doing::Swim);
    }
}

#[test]
fn a_fall_into_deep_water_ends_afloat_without_a_tumble() {
    let mut player = started(Isle.kept(Vec2::new(0.0, 20.0)));
    player.at.y = 2.0;
    player.doing = Doing::Air { top: 2.0 };
    let seen = run(&mut player, Wish::default(), 2.0);
    assert!(seen.iter().all(|one| !matches!(one.doing, Doing::Tumble { .. })));
    assert_eq!(player.doing, Doing::Swim);
}

#[test]
fn a_swimmer_changed_for_a_taller_one_that_can_stand_stands() {
    let mut player = started(Vec2::ZERO);
    let seen = run(&mut player, to(Vec2::new(1.0, 19.0)), 30.0);
    player = *seen.iter().find(|one| one.doing == Doing::Swim).unwrap();
    player.step(&Isle, &Wish::default(), Pace { float: 0.7, ..PACE }, DT);
    assert_eq!(player.doing, Doing::Stand);
    assert!((player.at.y - height(flat(player.at))).abs() < 1e-3);
}

#[test]
fn up_the_ramp_and_over_the_edge_is_a_fall_a_tumble_and_up_again() {
    let mut player = started(Vec2::ZERO);
    run(&mut player, to(Vec2::new(-4.4, -3.4)), 9.0).iter().for_each(sound);
    assert!(player.at.y > 1.4, "did not climb: {}", player.at);
    let stick = Wish { stick: Vec2::new(-0.2, 1.0), ..Wish::default() };
    let seen = run(&mut player, stick, 9.0);
    seen.iter().for_each(sound);
    let first = |test: fn(&Doing) -> bool| seen.iter().position(|one| test(&one.doing));
    let air = first(|doing| matches!(doing, Doing::Air { .. })).unwrap();
    let down = first(|doing| matches!(doing, Doing::Tumble { .. })).unwrap();
    assert!(air < down);
    assert!(seen.last().unwrap().at.y < 1.0);
    assert!(seen[down..].iter().any(|one| one.doing == Doing::Stand));
}

#[test]
fn a_jump_on_flat_ground_lands_on_its_feet() {
    let mut player = started(Vec2::ZERO);
    let seen = run(&mut player, does(Act::Jump), 1.5);
    let ground = height(Vec2::ZERO);
    let top = seen.iter().map(|one| one.at.y - ground).fold(0.0, f32::max);
    assert!((0.4..0.7).contains(&top), "{top}");
    assert!(seen.iter().all(|one| !matches!(one.doing, Doing::Tumble { .. })));
    assert_eq!(player.doing, Doing::Stand);
}

#[test]
fn sitting_near_the_log_uses_it_and_far_away_uses_the_ground() {
    let mut player = started(Vec2::ZERO);
    run(&mut player, does(Act::Sit), 9.0).iter().for_each(sound);
    assert_eq!(player.doing, Doing::Sit { seat: true }, "{}", player.at);
    assert!(turned(player.facing, SEAT_FACES).abs() < 0.05);
    run(&mut player, does(Act::Sit), 0.1);
    assert_eq!(player.doing, Doing::Stand);
    let mut player = started(Vec2::new(-4.0, 3.0));
    run(&mut player, does(Act::Sit), 1.0);
    assert_eq!(player.doing, Doing::Sit { seat: false });
}

#[test]
fn walking_ends_a_seat_and_a_wave_ends_by_itself() {
    let mut player = started(Vec2::ZERO);
    run(&mut player, does(Act::Wave), 1.0);
    assert!(matches!(player.doing, Doing::Wave { .. }));
    run(&mut player, Wish::default(), 1.5);
    assert_eq!(player.doing, Doing::Stand);
    player.doing = Doing::Sit { seat: false };
    run(&mut player, to(Vec2::new(1.0, 1.0)), 0.5);
    assert_eq!(player.doing, Doing::Stand);
}

#[test]
fn no_wandering_goes_too_far_out_or_ends_inside_something() {
    let mut player = started(Vec2::ZERO);
    let mut turn = 0.3_f32;
    for step in 0_u16..400 {
        turn += 2.4 + f32::from(step % 7) * 0.31;
        let act = (step % 9 == 4).then_some(Act::Jump);
        let wish = Wish { stick: Vec2::from_angle(turn), hurry: step % 3 == 0, goal: None, act, watch: None };
        run(&mut player, wish, 1.1).iter().for_each(sound);
    }
}
