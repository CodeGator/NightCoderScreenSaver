//! What happens, moment by moment: the typing, the two sets of ideas, their meeting, and the dark
//! in between, after which it all starts again somewhere else.
//!
//! Positions are in screen heights from the middle of the screen, y down.

use crate::art::{self, DIAGRAM_CELLS, GLASS, HEAD, MUG};
use crate::sky::{HOOT_LASTS, Outside, Sky, Weather};

/// The parts of one round, in seconds from its start.
const THINK: f32 = 10.0;
const ECHO: f32 = 15.0;
const SYNC: f32 = 21.0;
const FLASH: f32 = 26.0;
const ROUND: f32 = 34.0;
const ROUNDS: u32 = 3;
/// How long the picture takes to come up and go down, and how long it stays dark.
const RISE: f32 = 2.0;
const SINK: f32 = 3.0;
const DARK: f32 = 5.0;
pub const NIGHT: f32 = ROUND * ROUNDS as f32 + SINK + DARK;

/// A sip of coffee, in seconds into a round: the reach for the mug, the lift, the drink, setting it
/// down and coming back to the keys. It is over before the thinking starts.
const REACH: f32 = 2.0;
const GRASP: f32 = 3.2;
const AT_LIPS: f32 = 4.6;
const DRUNK: f32 = 6.6;
const SET_DOWN: f32 = 8.0;
const BACK: f32 = 9.2;

/// The number of ideas in the atlas that are lettered; the diagrams follow them.
pub const LETTERED: usize = 12;
/// The owl's "hoo", which follows the diagrams in the atlas.
pub const HOOT: usize = LETTERED + DIAGRAM_CELLS;

struct Random(u64);

impl Random {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / 16_777_216.0
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.next()
    }
}

/// Where the scene is put on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub offset: [f32; 2],
    pub scale: f32,
    /// Whether the window and the bookshelf have changed places.
    pub mirrored: bool,
}

/// One idea in the air.
#[derive(Clone, Copy)]
pub struct Thought {
    pub idea: usize,
    pub centre: [f32; 2],
    /// Height, and the angle it leans at.
    pub tall: f32,
    pub lean: f32,
    /// Below zero is behind the robot.
    pub depth: f32,
    pub colour: [f32; 4],
}

/// What is on the computer screen.
#[derive(Clone, PartialEq)]
pub struct Editor {
    pub file: usize,
    /// How many characters of the file have been written.
    pub typed: usize,
    pub cursor_shown: bool,
    /// The newest lines of the terminal, and what sort each is.
    pub terminal: Vec<(&'static str, Tone)>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
    Command,
    Plain,
    Good,
    Bad,
}

/// Everything that moves, as it is right now.
#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub light: f32,
    pub sync: f32,
    pub flash: f32,
    /// How bright the two orbits are.
    pub head_ring: f32,
    pub screen_ring: f32,
    pub tilt: f32,
    pub bob: f32,
    pub antenna: f32,
    pub left_hand: f32,
    pub right_hand: f32,
    /// How full the meter on the robot's back is.
    pub charge: f32,
    /// The right arm, which also sees to the coffee.
    pub elbow: [f32; 2],
    pub wrist: [f32; 2],
    /// The way the right hand points, one long.
    pub grip: [f32; 2],
    pub mug: [f32; 2],
    pub mug_tilt: f32,
    pub steam: f32,
    pub outside: Outside,
}

pub struct Model {
    random: Random,
    aspect: f32,
    lengths: Vec<usize>,
    /// Seconds into this night, and since the start.
    night: f32,
    pub time: f32,
    round: u32,
    failing: bool,
    /// The lean of the head, before the coffee has its say.
    lean: f32,
    /// The round of this night in which the robot stops for coffee.
    coffee: u32,
    sky: Sky,
    /// The chances of a sync failing: in the second round of a night, and in the others.
    failures: [f32; 2],
    /// The ideas of this round: at the head, then at the screen.
    head_ideas: Vec<usize>,
    screen_ideas: Vec<usize>,
    pub layout: Layout,
    pub editor: Editor,
    pub pose: Pose,
    pub thoughts: Vec<Thought>,
    keys: f32,
    pause: f32,
    /// How hard the hands are working, from 0 to 1.
    effort: f32,
}

fn ramp(t: f32, from: f32, to: f32) -> f32 {
    let x = ((t - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Model {
    /// `lengths` are those of the files that the robot works on, in characters.
    pub fn new(aspect: f32, seed: u64, lengths: Vec<usize>, failures: [f32; 2]) -> Self {
        let mut model = Self {
            random: Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1),
            aspect,
            editor: Editor {
                file: 0,
                typed: lengths[0] / 2,
                cursor_shown: true,
                terminal: vec![("> cargo test", Tone::Command)],
            },
            lengths,
            night: 0.0,
            time: 0.0,
            round: 0,
            failing: false,
            lean: 0.0,
            coffee: 0,
            sky: Sky::default(),
            failures,
            head_ideas: vec![],
            screen_ideas: vec![],
            layout: Layout {
                offset: [0.0, 0.0],
                scale: 1.0,
                mirrored: false,
            },
            pose: Pose::default(),
            thoughts: vec![],
            keys: 0.0,
            pause: 0.0,
            effort: 0.0,
        };
        model.new_place();
        model.new_coffee();
        model.new_sky();
        model.new_round();
        model.step(0.0);
        model
    }

    /// Puts the scene somewhere clearly different from where it was.
    fn new_place(&mut self) {
        let before = self.layout.offset[0];
        let mirrored = !self.layout.mirrored;
        let (left, right) = if mirrored {
            (-0.67, 0.94)
        } else {
            (-0.84, 0.88)
        };
        let half = self.aspect / 2.0;
        // Small enough to fit, with room to move about.
        let fits = (self.aspect - 0.04) / (right - left);
        let scale = self.random.between(0.80, 0.90).min(fits * 0.96);
        let (low, high) = (-half - left * scale, half - right * scale);
        let mut x = self.random.between(low, high.max(low));
        if (x - before).abs() < (high - low) * 0.35 {
            x = if before > (low + high) / 2.0 {
                low
            } else {
                high
            };
        }
        let y = self.random.between(-0.06, 0.04);
        self.layout = Layout {
            offset: [x, y],
            scale,
            mirrored,
        };
    }

    fn new_coffee(&mut self) {
        self.coffee = (self.random.next() * ROUNDS as f32) as u32 % ROUNDS;
    }

    fn new_sky(&mut self) {
        let random = &mut self.random;
        self.sky = Sky::new(|| random.next(), ROUND * ROUNDS as f32);
    }

    /// Sets tonight's weather, and has the owl arrive at once, to look at them.
    pub fn force_sky(&mut self, weather: Weather) {
        self.sky.force(weather);
    }

    fn new_round(&mut self) {
        // Sometimes it does not work out, most often in the second round.
        let chance = self.failures[usize::from(self.round != 1)];
        self.failing = self.random.next() < chance;
        let mut deck: Vec<usize> = (0..LETTERED).collect();
        for i in (1..deck.len()).rev() {
            deck.swap(i, (self.random.next() * (i + 1) as f32) as usize % (i + 1));
        }
        // The same diagram is in both minds.
        let shared =
            LETTERED + (self.random.next() * DIAGRAM_CELLS as f32) as usize % DIAGRAM_CELLS;
        let other = LETTERED + (shared - LETTERED + 1) % DIAGRAM_CELLS;
        self.head_ideas = vec![shared, deck[0], deck[1], deck[2], deck[3], deck[4]];
        self.screen_ideas = vec![shared, deck[5], deck[6], deck[7], other, deck[8], deck[9]];
    }

    fn say(&mut self, line: &'static str, tone: Tone) {
        self.editor.terminal.push((line, tone));
        if self.editor.terminal.len() > 3 {
            self.editor.terminal.remove(0);
        }
    }

    pub fn step(&mut self, dt: f32) {
        let before = self.night;
        self.time += dt;
        self.night += dt;
        if self.night >= NIGHT {
            self.night -= NIGHT;
            self.round = 0;
            self.new_place();
            self.new_coffee();
            self.new_sky();
            self.new_round();
            self.editor.file = (self.editor.file + 1) % self.lengths.len();
            self.editor.typed = self.lengths[self.editor.file] / 3;
            self.editor.terminal = vec![("> cargo test", Tone::Command)];
        }
        let working = ROUND * ROUNDS as f32;
        let round = ((self.night / ROUND) as u32).min(ROUNDS - 1);
        if self.night < working && round != self.round {
            self.round = round;
            self.new_round();
        }
        // Seconds into the round; held at its end while the night closes.
        let t = (self.night - self.round as f32 * ROUND).min(ROUND);
        let was = (before - self.round as f32 * ROUND).min(ROUND);
        let passed = |at: f32| was < at && t >= at;

        if passed(SYNC) {
            self.say("test sync::head_and_machine ... running", Tone::Plain);
        }
        if passed(FLASH) {
            if self.failing {
                self.say("error[E0499]: two minds borrowed at once", Tone::Bad);
            } else {
                self.say("test sync::head_and_machine ... ok", Tone::Good);
            }
        }
        if passed(FLASH + 4.0) {
            self.say("> cargo test", Tone::Command);
        }

        let burst = !self.failing && t > FLASH + 1.0 && t < ROUND - 1.0;
        let drinking = self.round == self.coffee && (REACH..BACK).contains(&t);
        let typing = self.night < working && !drinking && (t < THINK || burst);
        self.type_keys(dt, typing, burst);
        self.editor.cursor_shown = typing || (self.time * 1.8).fract() < 0.6;
        self.move_robot(dt, t);
        self.move_coffee(t);
        self.move_thoughts(t);
        let left = art::window(self.layout.mirrored)[0];
        self.pose.outside = self.sky.at(self.night, self.time, left);
        self.hoot();

        self.pose.light =
            ramp(self.night, 0.0, RISE) * (1.0 - ramp(self.night, working, working + SINK));
    }

    fn type_keys(&mut self, dt: f32, typing: bool, burst: bool) {
        self.pause -= dt;
        if typing && !burst && self.pause < -self.random.between(1.2, 3.5) {
            self.pause = self.random.between(0.3, 1.1);
        }
        let busy = typing && (burst || self.pause <= 0.0);
        if busy {
            self.keys += dt * if burst { 55.0 } else { 13.0 };
            while self.keys >= 1.0 {
                self.keys -= 1.0;
                self.editor.typed += 1;
                if self.editor.typed >= self.lengths[self.editor.file] {
                    self.editor.file = (self.editor.file + 1) % self.lengths.len();
                    self.editor.typed = self.lengths[self.editor.file] / 3;
                }
            }
        }
        let aim = if !busy {
            0.0
        } else if burst {
            1.0
        } else {
            0.55
        };
        self.effort += (aim - self.effort) * (dt * 9.0).min(1.0);
    }

    fn move_robot(&mut self, dt: f32, t: f32) {
        let time = self.time;
        let pondering = ramp(t, THINK, THINK + 1.5) * (1.0 - ramp(t, SYNC, SYNC + 2.0));
        let watching = ramp(t, ECHO, ECHO + 1.5) * (1.0 - ramp(t, FLASH, FLASH + 1.0));
        let jolt = if t > FLASH {
            (-(t - FLASH) * 4.0).exp()
        } else {
            0.0
        };
        let slump = if self.failing {
            ramp(t, FLASH, FLASH + 1.0) * (1.0 - ramp(t, ROUND - 2.0, ROUND))
        } else {
            0.0
        };
        let pose = &mut self.pose;
        // The head leans one way while thinking, then follows what is on the screen.
        let aim = pondering * (1.0 - watching) * -0.13 + watching * 0.07 * (time * 0.7).sin()
            - slump * 0.10;
        self.lean += (aim - self.lean) * (dt * 3.0).min(1.0);
        pose.tilt = self.lean;
        pose.bob = 0.0016 * (time * 1.7).sin() - 0.008 * jolt
            + 0.012 * slump
            + 0.0015 * self.effort * (time * 13.0).sin();
        // The antenna quivers as each idea arrives.
        let since = if (THINK..ECHO).contains(&t) {
            (t - THINK) % 0.7
        } else {
            9.0
        };
        pose.antenna =
            0.009 * (-since * 6.0).exp() * (time * 40.0).sin() + 0.012 * jolt * (time * 34.0).sin();
        pose.left_hand =
            self.effort * 0.085 * ((time * 17.0).sin() + 0.5 * (time * 29.0).sin()) / 1.5;
        pose.right_hand =
            self.effort * 0.085 * ((time * 19.0 + 2.0).sin() + 0.5 * (time * 31.0).sin()) / 1.5;
        let peak = if self.failing { 0.6 } else { 1.0 };
        pose.sync = ramp(t, SYNC, FLASH) * peak * (1.0 - ramp(t, FLASH + 0.4, FLASH + 2.0));
        pose.flash = if self.failing || t < FLASH {
            0.0
        } else {
            (-(t - FLASH) * 2.6).exp()
        };
        pose.charge = ramp(t, THINK, FLASH) * peak * (1.0 - ramp(t, FLASH + 3.0, ROUND));
    }

    /// The owl's call drifts up from where it sits.
    fn hoot(&mut self) {
        let owl = self.pose.outside.owl;
        let Some(since) = owl.hoot else {
            return;
        };
        let part = since / HOOT_LASTS;
        self.thoughts.push(Thought {
            idea: HOOT,
            centre: [
                owl.at[0] + 0.040 + 0.015 * part,
                owl.at[1] - 0.045 - 0.050 * part,
            ],
            tall: 0.036 + 0.012 * part,
            lean: -0.12,
            depth: -1.0,
            colour: [0.75, 0.80, 0.95, (part * 6.0).min(1.0) * (1.0 - part)],
        });
    }

    /// Where the right arm and the mug are.
    fn move_coffee(&mut self, t: f32) {
        // Outside the round in which it drinks, the arm stays at the keys.
        let t = if self.round == self.coffee { t } else { 0.0 };
        let reach = ramp(t, REACH, GRASP);
        let lift = ramp(t, GRASP, AT_LIPS) * (1.0 - ramp(t, DRUNK, SET_DOWN));
        let back = ramp(t, SET_DOWN, BACK);
        let held = reach * (1.0 - back);
        let tip = ramp(t, AT_LIPS, AT_LIPS + 0.8) * (1.0 - ramp(t, DRUNK - 0.6, DRUNK));

        let [x, y] = HEAD;
        let mix =
            |a: [f32; 2], b: [f32; 2], f: f32| [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
        // At the lips the mug is just past the head, which hides part of it.
        let lips = [x + 0.082, y + 0.028];
        let mut mug = mix(MUG, lips, lift);
        // It is carried up and over, not dragged along a straight line.
        mug[1] -= 0.05 * (lift * std::f32::consts::PI).sin();

        let keys = [x + 0.178, y + 0.270];
        // The hand takes the mug from the near side, and ends up under and beyond it.
        let holding = mix(
            [mug[0] - 0.052, mug[1] + 0.012],
            [mug[0] + 0.050, mug[1] + 0.040],
            lift,
        );
        let mut wrist = mix(keys, holding, held);
        let at_keys = [x + 0.288, y + 0.345];
        let out = [x + 0.385, y + 0.315];
        let raised = [x + 0.285, y + 0.190];
        let elbow = mix(at_keys, mix(out, raised, lift), held);

        // Typing swings the hand about the elbow.
        let swing = self.pose.right_hand * (1.0 - held);
        let (sin, cos) = swing.sin_cos();
        let (dx, dy) = (wrist[0] - elbow[0], wrist[1] - elbow[1]);
        wrist = [
            elbow[0] + cos * dx - sin * dy,
            elbow[1] + sin * dx + cos * dy,
        ];

        let to_mug = [mug[0] - wrist[0], mug[1] - wrist[1]];
        let long = to_mug[0].hypot(to_mug[1]).max(1e-4);
        let way = mix([-0.32, -0.95], [to_mug[0] / long, to_mug[1] / long], held);
        let long = way[0].hypot(way[1]).max(1e-4);

        let pose = &mut self.pose;
        pose.elbow = elbow;
        pose.wrist = wrist;
        pose.grip = [way[0] / long, way[1] / long];
        pose.mug = mug;
        pose.mug_tilt = -0.65 * tip;
        pose.steam = 1.0 - lift;
        // The head comes round to meet the mug and tips back with it.
        pose.tilt += 0.16 * tip;
        pose.bob -= 0.008 * tip;
    }

    fn move_thoughts(&mut self, t: f32) {
        const WARM: [[f32; 3]; 3] = [[1.0, 0.66, 0.26], [1.0, 0.46, 0.50], [0.78, 0.55, 1.0]];
        const COOL: [[f32; 3]; 3] = [[0.28, 0.85, 1.0], [0.35, 1.0, 0.72], [0.55, 0.68, 1.0]];
        const RED: [f32; 3] = [1.0, 0.22, 0.18];
        let middle = [(GLASS[0] + GLASS[2]) / 2.0, (GLASS[1] + GLASS[3]) / 2.0];
        let sync = self.pose.sync;
        let flash = self.pose.flash;
        // After the flash, the ideas rush into the screen, or, when it fails, fly apart.
        let gone = ramp(t, FLASH + 0.3, FLASH + 1.8);
        let spread = if self.failing {
            1.0 + 0.8 * gone
        } else {
            1.0 - gone
        };
        // They turn faster as the two minds draw together.
        let turned = |speed: f32| {
            let quick = (t - SYNC).clamp(0.0, FLASH + 2.0 - SYNC);
            speed * (t + quick * quick * 0.22)
        };
        self.thoughts.clear();
        let mut ring = |ideas: &[usize],
                        start: f32,
                        centre: [f32; 2],
                        radii: [f32; 2],
                        speed: f32,
                        tints: [[f32; 3]; 3],
                        head: bool| {
            let mut most: f32 = 0.0;
            for (n, &idea) in ideas.iter().enumerate() {
                let born = start + 0.7 * n as f32;
                let shown = ramp(t, born, born + 0.8) * (1.0 - gone);
                if shown <= 0.0 {
                    continue;
                }
                most = most.max(shown);
                let a =
                    (n as f32 * 360.0 / ideas.len() as f32 + 200.0 + turned(speed)).to_radians();
                let depth = a.sin();
                let grown = 0.6 + 0.4 * ramp(t, born, born + 0.8);
                let tall = if idea >= LETTERED { 0.105 } else { 0.050 };
                let mut tint = tints[n % 3];
                if self.failing && t > FLASH {
                    tint = RED;
                }
                let bright = (0.75 + 0.20 * depth + 0.45 * sync + 0.9 * flash) * shown;
                // What was thought rises from the head; what is echoed comes out of the screen.
                let out = ramp(t, born, born + 1.0) * spread;
                let home = if head {
                    [centre[0], centre[1] - 0.05]
                } else {
                    middle
                };
                let goal = [centre[0] + radii[0] * a.cos(), centre[1] + radii[1] * depth];
                let at = if t > FLASH && !self.failing {
                    middle
                } else {
                    home
                };
                self.thoughts.push(Thought {
                    idea,
                    centre: [
                        at[0] + (goal[0] - at[0]) * out,
                        at[1] + (goal[1] - at[1]) * out,
                    ],
                    tall: tall * (1.0 + 0.11 * depth) * grown * (1.0 + 0.12 * sync),
                    lean: 0.10 * a.cos() * depth.signum(),
                    depth,
                    colour: [tint[0], tint[1], tint[2], bright],
                });
            }
            most
        };
        let head = [HEAD[0], HEAD[1] - 0.015];
        let screen = [middle[0], middle[1] - 0.01];
        let at_head = ring(
            &self.head_ideas,
            THINK,
            head,
            [0.245, 0.092],
            15.0,
            WARM,
            true,
        );
        let at_screen = ring(
            &self.screen_ideas,
            ECHO,
            screen,
            [0.55, 0.215],
            -10.0,
            COOL,
            false,
        );
        self.pose.head_ring = at_head * (1.0 + sync + 2.0 * flash);
        self.pose.screen_ring = at_screen * (1.0 + sync + 2.0 * flash);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(model: &mut Model, seconds: f32) {
        for _ in 0..(seconds * 60.0) as u32 {
            model.step(1.0 / 60.0);
        }
    }

    #[test]
    fn goes_dark_and_starts_again_elsewhere() {
        for aspect in [4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0] {
            let mut model = Model::new(aspect, 3, vec![900, 700], [0.7, 0.0]);
            let first = model.layout;
            run(&mut model, NIGHT - 2.0);
            assert_eq!(model.pose.light, 0.0);
            run(&mut model, 4.0);
            assert!(model.pose.light > 0.5);
            assert_ne!(model.layout, first);
        }
    }

    #[test]
    fn takes_one_sip_a_night_and_puts_the_mug_back() {
        let mut model = Model::new(16.0 / 9.0, 11, vec![900, 700], [0.0, 0.0]);
        let (mut sips, mut away) = (0, false);
        for _ in 0..((NIGHT - 1.0) * 60.0) as u32 {
            model.step(1.0 / 60.0);
            let lifted = model.pose.mug[0] < HEAD[0] + 0.1;
            sips += u32::from(lifted && !away);
            away = lifted;
        }
        assert_eq!(sips, 1);
        assert_eq!(model.pose.mug, MUG);
    }

    #[test]
    fn the_first_round_syncs_and_lights_up() {
        let mut model = Model::new(16.0 / 9.0, 5, vec![900, 700], [0.7, 0.0]);
        run(&mut model, FLASH - 0.05);
        assert!(
            model.pose.sync > 0.95
                && model.thoughts.iter().filter(|t| t.idea != HOOT).count() == 13
        );
        run(&mut model, 0.2);
        assert!(model.pose.flash > 0.5);
    }
}
