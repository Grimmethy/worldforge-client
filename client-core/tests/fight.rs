use client_core::controls::{flick, shortest, side_of, Controls, Feel, Side};
use client_core::raid::{News, Raid, RaidRules, Sees};
use std::f64::consts::{FRAC_PI_2, PI};

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} is not {b}");
}

#[test]
fn the_last_mouse_direction_is_the_side() {
    assert_eq!(side_of(Side::Left, 20.0, 3.0, 8.0), Side::Right);
    assert_eq!(side_of(Side::Right, -20.0, 3.0, 8.0), Side::Left);
    assert_eq!(side_of(Side::Right, 3.0, -20.0, 8.0), Side::High);
    assert_eq!(side_of(Side::Left, 3.0, 20.0, 8.0), Side::Left, "down is no side");
    assert_eq!(side_of(Side::High, 5.0, 0.0, 8.0), Side::High, "a nudge changes nothing");
}

#[test]
fn slow_small_steps_add_up_but_old_ones_are_forgotten() {
    let mut c = Controls::new(Feel::default(), 0.0);
    for _ in 0..6 {
        c.look(-3.0, 0.0, 0.016);
    }
    assert_eq!(c.side, Side::Left);
    let mut c = Controls::new(Feel::default(), 0.0);
    for _ in 0..6 {
        c.look(-3.0, 0.0, 1.0);
    }
    assert_eq!(c.side, Side::Right);
}

#[test]
fn a_tap_keeps_the_side_and_a_flick_picks_one() {
    let f = Feel::default();
    assert_eq!(flick(9.0, 9.0, &f), None);
    assert_eq!(flick(-20.0, 5.0, &f), Some(Side::Left));
    assert_eq!(flick(20.0, 5.0, &f), Some(Side::Right));
    assert_eq!(flick(5.0, -20.0, &f), Some(Side::High));
}

#[test]
fn you_face_where_the_camera_looks_and_free_look_leaves_you_alone() {
    let mut c = Controls::new(Feel::default(), 0.4);
    c.look(200.0, 0.0, 0.01);
    c.step(0.016);
    near(c.facing, 0.4 - 200.0 * 0.0028);
    let (facing, side) = (c.facing, c.side);
    c.free_look(true);
    c.look(-400.0, 0.0, 0.01);
    c.step(0.016);
    near(c.facing, facing);
    assert_eq!(c.side, side);
    assert!(shortest(c.camera + PI - facing).abs() > 1.0);
    c.free_look(false);
    for _ in 0..60 {
        c.step(0.016);
    }
    assert!(shortest(c.camera + PI - facing).abs() < 0.05, "the camera comes back behind you");
    assert!(shortest(c.facing - facing).abs() < 0.05, "and you did not turn");
}

#[test]
fn the_camera_stops_at_the_ground_and_overhead() {
    let mut c = Controls::new(Feel::default(), 0.0);
    c.look(0.0, 1e6, 0.01);
    near(c.tip, 1.2);
    c.look(0.0, -1e6, 0.01);
    near(c.tip, -0.12);
}

#[test]
fn walking_goes_where_you_push_and_backwards_is_slower() {
    let c = Controls::new(Feel::default(), 0.0);
    let ahead = c.walk(0.0, -1.0).unwrap();
    near(ahead.way, 0.0);
    near(ahead.pace, 1.0);
    near(c.walk(1.0, 0.0).unwrap().way, -FRAC_PI_2);
    near(c.walk(-1.0, 0.0).unwrap().way, FRAC_PI_2);
    near(c.walk(0.0, 1.0).unwrap().pace, 0.75);
    near(c.walk(0.0, -0.2).unwrap().pace, 0.55);
    assert!(c.walk(0.1, 0.0).is_none());
    near(c.dodge(0.0, 0.0).abs(), PI);
    near(c.dodge(1.0, 0.0), -FRAC_PI_2);
}

const GOBLIN: RaidRules =
    RaidRules { within: 4.0, rest_s: [2.0, 6.0], wind_s: [0.8, 1.2], tell_s: 0.25, strike: 1.12, crowd: 0.95, give_up_s: 5.0, pace: 0.85 };
const DT: f64 = 1.0 / 64.0;

fn sees(near: f64, towards: f64) -> Sees {
    Sees { near, towards, target_up: true, ready: true }
}

/// Steps until something happens; gives the news and the seconds it took.
fn until(raid: &mut Raid, s: Sees) -> (Option<News>, f64) {
    for i in 1..2000 {
        if let Some(n) = raid.step(DT, s, &mut || 0.5).news {
            return (Some(n), f64::from(i) * DT);
        }
    }
    (None, 0.0)
}

#[test]
fn a_raid_goes_weapon_up_tell_swing_and_cannot_turn_after_the_tell() {
    let mut g = Raid::new(GOBLIN, &mut || 0.5);
    let (news, after) = until(&mut g, sees(3.0, 0.0));
    assert_eq!(news, Some(News::Raised(Side::Left)));
    assert!((after - 4.0).abs() < 0.1, "{after}");
    assert_eq!(g.threatens(), Some(Side::Left));
    let run = g.step(DT, sees(3.0, 0.7), &mut || 0.5);
    assert_eq!((run.look, run.pace), (0.7, 0.85));
    let (news, after) = until(&mut g, sees(1.0, 0.7));
    assert_eq!(news, Some(News::Tell(Side::Left)));
    assert!(after > 0.9, "it winds up first: {after}");
    let still = g.step(DT, sees(1.0, 2.0), &mut || 0.5);
    assert_eq!((still.look, still.pace), (0.7, 0.0), "you stepped aside and it still looks where you were");
    let (news, after) = until(&mut g, sees(1.0, 2.0));
    assert_eq!(news, Some(News::Swing(Side::Left)));
    assert!((after - 0.25).abs() < 0.04, "{after}");
    g.stop(&mut || 0.5);
    assert_eq!(g.threatens(), None);
}

#[test]
fn it_waits_while_you_are_far_down_or_it_is_not_ready_and_gives_up_a_long_chase() {
    for s in [sees(5.0, 0.0), Sees { target_up: false, ..sees(1.0, 0.0) }, Sees { ready: false, ..sees(1.0, 0.0) }] {
        assert_eq!(until(&mut Raid::new(GOBLIN, &mut || 0.5), s).0, None);
    }
    let mut g = Raid::new(GOBLIN, &mut || 0.5);
    until(&mut g, sees(3.0, 0.0));
    let (news, after) = until(&mut g, sees(3.0, 0.0));
    assert_eq!(news, Some(News::GaveUp));
    assert!((after - 5.0).abs() < 0.1, "{after}");
    let mut g = Raid::new(GOBLIN, &mut || 0.5);
    until(&mut g, sees(3.0, 0.0));
    let down = Sees { target_up: false, ..sees(1.0, 0.0) };
    assert_eq!(until(&mut g, down).0, Some(News::GaveUp));
}
