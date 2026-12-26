//! What goes on outside the window: a different weather each night, and now and then an owl.
//!
//! Positions are in screen heights from the middle of the screen, y down.

/// The number of kinds of weather, and their names for `/shot`.
pub const WEATHERS: [(&str, Weather); 6] = [
    ("clear", Weather::Clear),
    ("cloudy", Weather::Cloudy),
    ("rain", Weather::Rain),
    ("storm", Weather::Storm),
    ("snow", Weather::Snow),
    ("fog", Weather::Fog),
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Weather {
    #[default]
    Clear,
    Cloudy,
    Rain,
    Storm,
    Snow,
    Fog,
}

/// The owl comes on about this share of nights, though never in a storm.
const OWL_CHANCE: f32 = 0.6;
/// How long it takes to fly in or out, and how long it stays in all.
const FLIGHT: f32 = 1.6;
const STAY: f32 = 20.0;
/// When it hoots, in seconds after it arrives.
const HOOTS: [f32; 4] = [5.0, 6.3, 13.0, 14.3];
/// How long a hoot hangs in the air.
pub const HOOT_LASTS: f32 = 1.8;

/// The owl, as it is right now.
#[derive(Clone, Copy, Default)]
pub struct Owl {
    pub here: bool,
    pub at: [f32; 2],
    /// How open its eyes are, from 0 to 1.
    pub eyes: f32,
    /// How far its wings are raised in flight, from 0 to 1.
    pub flap: f32,
    /// Which way its face is turned, from -1 to 1.
    pub turn: f32,
    /// How much it has puffed itself up to hoot.
    pub puff: f32,
    /// How long ago it last hooted, if the sound is still in the air.
    pub hoot: Option<f32>,
}

#[derive(Clone, Copy, Default)]
pub struct Outside {
    pub cloud: f32,
    pub rain: f32,
    pub snow: f32,
    pub fog: f32,
    /// How hard the branches are blown about.
    pub wind: f32,
    /// How bright the lightning is, and where across the window it strikes, from 0 to 1.
    pub bolt: f32,
    pub bolt_at: f32,
    pub owl: Owl,
}

/// One night's weather and visitor.
#[derive(Default)]
pub struct Sky {
    pub weather: Weather,
    /// When in the night the owl arrives, if it does.
    pub owl_at: Option<f32>,
    /// When lightning strikes, and where.
    bolts: Vec<(f32, f32)>,
}

fn ramp(t: f32, from: f32, to: f32) -> f32 {
    let x = ((t - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Sky {
    /// `random` gives numbers from 0 to 1, and `lasts` is how long the night is lit.
    pub fn new(mut random: impl FnMut() -> f32, lasts: f32) -> Self {
        let pick = random();
        let weather = match () {
            () if pick < 0.32 => Weather::Clear,
            () if pick < 0.48 => Weather::Cloudy,
            () if pick < 0.66 => Weather::Rain,
            () if pick < 0.80 => Weather::Storm,
            () if pick < 0.93 => Weather::Snow,
            () => Weather::Fog,
        };
        let comes = random() < OWL_CHANCE;
        let when = 6.0 + random() * (lasts - STAY - 12.0);
        let mut bolts = vec![];
        let mut t = 4.0 + random() * 8.0;
        while t < lasts {
            bolts.push((t, 0.1 + 0.8 * random()));
            t += 7.0 + random() * 14.0;
        }
        Self {
            weather,
            owl_at: (comes && weather != Weather::Storm).then_some(when),
            bolts,
        }
    }

    /// Sets the weather, to look at it: the owl arrives at once unless it storms, when lightning
    /// strikes at seven seconds.
    pub fn force(&mut self, weather: Weather) {
        self.weather = weather;
        self.owl_at = (weather != Weather::Storm).then_some(1.0);
        self.bolts = vec![(6.9, 0.72)];
    }

    /// How things stand `night` seconds into the night, with the window's left side at `left`.
    pub fn at(&self, night: f32, time: f32, left: f32) -> Outside {
        use Weather::*;
        let gust = 0.5 + 0.5 * (time * 0.37).sin() * (time * 0.91).sin();
        let mut out = Outside {
            cloud: match self.weather {
                Clear => 0.0,
                Cloudy => 0.75,
                Rain | Storm => 0.95,
                Snow => 0.6,
                Fog => 0.3,
            },
            rain: match self.weather {
                Rain => 0.7,
                Storm => 1.0,
                _ => 0.0,
            },
            snow: f32::from(u8::from(self.weather == Snow)),
            fog: f32::from(u8::from(self.weather == Fog)),
            wind: match self.weather {
                Storm => 0.7 + 0.3 * gust,
                Rain => 0.3 * gust,
                Cloudy => 0.4 * gust,
                _ => 0.08 * gust,
            },
            ..Outside::default()
        };
        if self.weather == Storm {
            for &(at, place) in &self.bolts {
                let since = night - at;
                if (0.0..1.0).contains(&since) {
                    // Two quick flickers, the second fading away.
                    let second = if since > 0.16 {
                        (-(since - 0.16) * 5.0).exp()
                    } else {
                        0.0
                    };
                    out.bolt = second.max(if since < 0.08 { 0.8 } else { 0.0 });
                    out.bolt_at = place;
                }
            }
        }
        out.owl = self.owl(night, left);
        out
    }

    fn owl(&self, night: f32, left: f32) -> Owl {
        let Some(age) = self.owl_at.map(|at| night - at) else {
            return Owl::default();
        };
        if !(0.0..STAY).contains(&age) {
            return Owl::default();
        }
        let perch = [left + 0.108, -0.070];
        let from = [left + 0.40, -0.34];
        let to = [left - 0.07, -0.36];
        let coming = ramp(age, 0.0, FLIGHT);
        let going = ramp(age, STAY - FLIGHT, STAY);
        let flying = age < FLIGHT || age > STAY - FLIGHT;
        let mix =
            |a: [f32; 2], b: [f32; 2], f: f32| [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
        let at = if going > 0.0 {
            mix(perch, to, going)
        } else {
            mix(from, perch, coming)
        };
        // A blink every few seconds.
        let blink = (age % 3.3 - 3.0).abs() < 0.09;
        let hoot = HOOTS
            .iter()
            .rev()
            .map(|&h| age - h)
            .find(|since| (0.0..HOOT_LASTS).contains(since));
        Owl {
            here: true,
            at,
            eyes: if blink { 0.08 } else { 1.0 },
            flap: if flying {
                0.5 + 0.5 * (age * 20.0).sin()
            } else {
                0.0
            },
            turn: ramp(age, 8.0, 8.5) * (1.0 - ramp(age, 11.0, 11.5)),
            puff: hoot.map_or(0.0, |h| (h * 9.0).min(std::f32::consts::PI).sin().max(0.0)),
            hoot,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_owl_comes_and_goes() {
        let sky = Sky {
            owl_at: Some(10.0),
            ..Sky::default()
        };
        assert!(!sky.at(9.0, 0.0, -0.8).owl.here);
        let perched = sky.at(14.0, 0.0, -0.8).owl;
        assert!(perched.here && perched.flap == 0.0);
        assert!(sky.at(15.1, 0.0, -0.8).owl.hoot.is_some());
        assert!(!sky.at(10.0 + STAY, 0.0, -0.8).owl.here);
    }

    #[test]
    fn lightning_only_in_a_storm() {
        let mut sky = Sky {
            weather: Weather::Storm,
            bolts: vec![(5.0, 0.5)],
            ..Sky::default()
        };
        assert!(sky.at(5.2, 0.0, 0.0).bolt > 0.5);
        sky.weather = Weather::Rain;
        assert_eq!(sky.at(5.2, 0.0, 0.0).bolt, 0.0);
    }
}
