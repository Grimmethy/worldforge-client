//! How an attacker goes for you: weapon up, run in, a tell, the swing.
//!
//! The tell is the promise to the player: from that moment the attacker cannot turn after you, so stepping aside works,
//! and a guard put up then can parry. Every number is handed in from the rules pack (`goblin_raid` in MechanicsForge).
use crate::controls::Side;

/// The numbers of one kind of attacker. Lengths in metres, times in seconds.
#[derive(Clone, Copy, Debug)]
pub struct RaidRules {
    pub within: f64,
    pub rest_s: [f64; 2],
    pub wind_s: [f64; 2],
    pub tell_s: f64,
    pub strike: f64,
    pub crowd: f64,
    pub give_up_s: f64,
    pub pace: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Resting { left: f64 },
    Wound { held: f64, wind: f64 },
    Telling { left: f64 },
    Swinging,
}

/// What the attacker sees this moment.
#[derive(Clone, Copy, Debug)]
pub struct Sees {
    /// How far away you are, and in which direction.
    pub near: f64,
    pub towards: f64,
    /// You are on your feet.
    pub target_up: bool,
    /// It can start: not hurt, not running away, breath enough.
    pub ready: bool,
}

/// Something that has just happened, for the screen to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    Raised(Side),
    Tell(Side),
    Swing(Side),
    GaveUp,
}

/// Where to look, how fast to run (0 to 1), and the news.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Move {
    pub look: f64,
    pub pace: f64,
    pub news: Option<News>,
}

/// One attacker's mind.
#[derive(Clone, Debug)]
pub struct Raid {
    rules: RaidRules,
    phase: Phase,
    side: Side,
    look: f64,
}

fn between(range: [f64; 2], roll: &mut dyn FnMut() -> f64) -> f64 {
    range[0] + (range[1] - range[0]) * roll()
}

impl Raid {
    /// `roll` gives numbers from 0 up to 1.
    pub fn new(rules: RaidRules, roll: &mut dyn FnMut() -> f64) -> Self {
        Raid { rules, phase: Phase::Resting { left: between(rules.rest_s, roll) }, side: Side::Right, look: 0.0 }
    }

    /// The side its blow comes from, while its weapon is up. Show it when the player is near enough to see it.
    pub fn threatens(&self) -> Option<Side> {
        (!matches!(self.phase, Phase::Resting { .. })).then_some(self.side)
    }

    /// Kicked, hurt, blocked, or simply done: it rests before the next try.
    pub fn stop(&mut self, roll: &mut dyn FnMut() -> f64) {
        self.phase = Phase::Resting { left: between(self.rules.rest_s, roll) };
    }

    pub fn step(&mut self, dt: f64, sees: Sees, roll: &mut dyn FnMut() -> f64) -> Move {
        let r = self.rules;
        let mut news = None;
        let mut pace = 0.0;
        match self.phase {
            Phase::Resting { left } => {
                self.look = sees.towards;
                if sees.target_up && sees.ready && sees.near < r.within {
                    let left = left - dt;
                    self.phase = Phase::Resting { left };
                    if left < 0.0 {
                        self.side = [Side::Right, Side::Left, Side::High][((roll() * 3.0) as usize).min(2)];
                        self.phase = Phase::Wound { held: 0.0, wind: between(r.wind_s, roll) };
                        news = Some(News::Raised(self.side));
                    }
                }
            }
            Phase::Wound { held, wind } => {
                self.look = sees.towards;
                let held = held + dt;
                self.phase = Phase::Wound { held, wind };
                if !sees.target_up || held > r.give_up_s {
                    self.stop(roll);
                    news = Some(News::GaveUp);
                } else if sees.near < r.strike && held > wind {
                    self.phase = Phase::Telling { left: r.tell_s };
                    news = Some(News::Tell(self.side));
                } else if sees.near > r.crowd {
                    pace = r.pace;
                }
            }
            Phase::Telling { left } => {
                let left = left - dt;
                self.phase = Phase::Telling { left };
                if left <= 0.0 {
                    self.phase = Phase::Swinging;
                    news = Some(News::Swing(self.side));
                }
            }
            Phase::Swinging => {} // until somebody calls `stop`
        }
        Move { look: self.look, pace, news }
    }
}
