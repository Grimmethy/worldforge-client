//! Turning mouse, touch and keys into what a fighter does.
//!
//! The camera decides where you look and your character faces the same way. The way the mouse (or thumb) last went is
//! the side you swing from or guard. Holding free look turns the camera alone; letting go brings it back behind you.
//! Angles are radians, x is right, y is down on the screen. How things feel is in [`Feel`]; rules numbers are not here.
use std::f64::consts::{PI, TAU};

/// Where a swing starts, or where a guard is held, as you see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    Right,
    Left,
    High,
}

/// How the controls feel. Not rules: a player may change these.
#[derive(Clone, Copy, Debug)]
pub struct Feel {
    /// Camera turn for one step of the mouse.
    pub turn: f64,
    /// Up and down, as a share of `turn`.
    pub tilt: f64,
    /// Lowest and highest camera.
    pub tip: [f64; 2],
    /// How quickly an old mouse movement is forgotten, in seconds.
    pub forget_s: f64,
    /// A mouse movement shorter than this does not change the side.
    pub nudge: f64,
    /// A thumb on a button must slide this far to pick a side.
    pub flick: f64,
    /// Sticks closer to the middle than this do nothing.
    pub dead: f64,
    /// The slowest walk, and the share of speed left when walking backwards.
    pub slowest: f64,
    pub backwards: f64,
    /// How fast the camera comes back after free look.
    pub back: f64,
}

impl Default for Feel {
    fn default() -> Self {
        Feel { turn: 0.0028, tilt: 0.7, tip: [-0.12, 1.2], forget_s: 0.16, nudge: 8.0, flick: 14.0, dead: 0.15, slowest: 0.55, backwards: 0.75, back: 12.0 }
    }
}

/// The shortest way round to an angle.
pub fn shortest(angle: f64) -> f64 {
    let a = angle.rem_euclid(TAU);
    if a > PI {
        a - TAU
    } else {
        a
    }
}

/// The side a movement points at. Too short, or downwards: the last one stays.
pub fn side_of(last: Side, x: f64, y: f64, least: f64) -> Side {
    if x.hypot(y) < least {
        last
    } else if -y > x.abs() {
        Side::High
    } else if x.abs() < y {
        last
    } else if x < 0.0 {
        Side::Left
    } else {
        Side::Right
    }
}

/// A thumb that slid over the swing or block button. None: still a tap, so the last side counts.
pub fn flick(x: f64, y: f64, feel: &Feel) -> Option<Side> {
    if x.hypot(y) <= feel.flick {
        None
    } else if -y > x.abs() {
        Some(Side::High)
    } else if x < 0.0 {
        Some(Side::Left)
    } else {
        Some(Side::Right)
    }
}

/// Where to go, and how fast (0 to 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walk {
    pub way: f64,
    pub pace: f64,
}

/// The camera, the way you face, and the side you would swing from.
#[derive(Clone, Debug)]
pub struct Controls {
    pub feel: Feel,
    pub camera: f64,
    pub tip: f64,
    pub facing: f64,
    pub side: Side,
    free: bool,
    returning: bool,
    trail: [f64; 2],
}

impl Controls {
    pub fn new(feel: Feel, facing: f64) -> Self {
        Controls { feel, camera: shortest(facing + PI), tip: 0.36, facing, side: Side::Right, free: false, returning: false, trail: [0.0; 2] }
    }

    /// The mouse (or a thumb on the open screen) moved, `since_s` after the last time.
    pub fn look(&mut self, dx: f64, dy: f64, since_s: f64) {
        let f = self.feel;
        self.camera = shortest(self.camera - dx * f.turn);
        self.tip = (self.tip + dy * f.turn * f.tilt).clamp(f.tip[0], f.tip[1]);
        if self.free {
            return; // looking around does not change the side you fight from
        }
        let keep = (-since_s / f.forget_s).exp();
        self.trail = [self.trail[0] * keep + dx, self.trail[1] * keep + dy];
        self.side = side_of(self.side, self.trail[0], self.trail[1], f.nudge);
    }

    /// Hold to look around without turning your character.
    pub fn free_look(&mut self, on: bool) {
        if self.free != on {
            self.free = on;
            self.returning = !on;
        }
    }

    /// Bring the camera back behind you after free look, and face where it looks otherwise.
    pub fn step(&mut self, dt: f64) {
        if self.free {
            return;
        }
        if self.returning {
            let left = shortest(self.facing + PI - self.camera);
            self.camera = shortest(self.camera + left * (1.0 - (-self.feel.back * dt).exp()));
            self.returning = left.abs() >= 0.03;
        } else {
            self.facing = shortest(self.camera + PI);
        }
    }

    /// Keys or stick: x to the right, y towards you. You keep facing where the camera looks, so left is a side step.
    pub fn walk(&self, x: f64, y: f64) -> Option<Walk> {
        let far = x.hypot(y);
        if far < self.feel.dead {
            return None;
        }
        let slow = if y / far.max(1.0) > 0.3 { self.feel.backwards } else { 1.0 };
        Some(Walk { way: shortest(self.facing + x.atan2(y) - PI), pace: far.clamp(self.feel.slowest, 1.0) * slow })
    }

    /// Which way a dodge goes: where you are walking to, or straight back.
    pub fn dodge(&self, x: f64, y: f64) -> f64 {
        self.walk(x, y).map_or(shortest(self.facing + PI), |w| w.way)
    }
}
