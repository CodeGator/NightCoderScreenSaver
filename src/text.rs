//! Everything lettered: what is on the computer screen, and the ideas that swirl about.

use crate::model::{Editor, Tone};
use fontdue::{Font, FontSettings, Metrics};
use std::collections::HashMap;
use tiny_skia::*;

pub const SCREEN: (usize, usize) = (1280, 720);
pub const ATLAS: (usize, usize) = (2048, 1024);

fn font() -> Result<Font, String> {
    let windows = std::env::var_os("WINDIR").ok_or("WINDIR is not set")?;
    let path = std::path::Path::new(&windows)
        .join("Fonts")
        .join("consola.ttf");
    let bytes = std::fs::read(path).map_err(|e| format!("Consolas could not be read: {e}"))?;
    Font::from_bytes(bytes, FontSettings::default()).map_err(str::to_string)
}

/// Writes one line into a picture of `size`, taking the greater of old and new coverage.
/// `plot` is called with each touched pixel. Returns where the line ended.
fn write(
    font: &Font,
    text: &str,
    (x, baseline): (f32, f32),
    px: f32,
    size: (usize, usize),
    mut plot: impl FnMut(usize, f32),
) -> f32 {
    let mut pen = x;
    for letter in text.chars() {
        let (m, coverage) = font.rasterize(letter, px);
        let left = pen.round() as i32 + m.xmin;
        let top = baseline as i32 - m.ymin - m.height as i32;
        for y in 0..m.height {
            for x in 0..m.width {
                let (tx, ty) = (left + x as i32, top + y as i32);
                if (0..size.0 as i32).contains(&tx) && (0..size.1 as i32).contains(&ty) {
                    plot(
                        ty as usize * size.0 + tx as usize,
                        f32::from(coverage[y * m.width + x]) / 255.0,
                    );
                }
            }
        }
        pen += m.advance_width;
    }
    pen
}

/// The files the robot is working on.
const FILES: [(&str, &str); 3] = [
    ("solver.rs", SOLVER),
    ("mind.rs", MIND),
    ("dream.rs", DREAM),
];

pub fn lengths() -> Vec<usize> {
    FILES.iter().map(|f| f.1.chars().count()).collect()
}

const SOLVER: &str = r#"use crate::night::{Idea, Mind};

/// Holds a thought until it makes sense.
pub struct Solver {
    ideas: Vec<Idea>,
    focus: f32,
}

impl Solver {
    pub fn think(&mut self, mind: &Mind) -> Option<Idea> {
        let mut best = None;
        for idea in &self.ideas {
            let score = mind.weigh(idea) * self.focus;
            if score > 0.82 {
                best = Some(idea.clone());
            }
        }
        // TODO: why does this only work after midnight?
        best.or_else(|| mind.wander(0.25))
    }

    pub fn sync(&mut self, other: &Idea) -> bool {
        match self.think(&Mind::quiet()) {
            Some(mine) if mine.matches(other) => {
                self.focus += 0.1;
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn head_and_machine() {
        let mut solver = Solver::default();
        let idea = Idea::from("a tree of thoughts");
        assert!(solver.sync(&idea));
    }
}
"#;

const MIND: &str = r#"use std::collections::VecDeque;

/// Everything that is being held in mind.
#[derive(Default)]
pub struct Mind {
    queue: VecDeque<Idea>,
    calm: f32,
}

#[derive(Clone, PartialEq)]
pub struct Idea {
    pub name: String,
    pub weight: f32,
}

impl Mind {
    pub fn quiet() -> Self {
        Self { calm: 1.0, ..Self::default() }
    }

    pub fn weigh(&self, idea: &Idea) -> f32 {
        let noise = 1.0 - self.calm;
        idea.weight * (1.0 - 0.5 * noise)
    }

    pub fn remember(&mut self, idea: Idea) {
        if self.queue.len() == 7 {
            // Seven is all there is room for.
            self.queue.pop_front();
        }
        self.queue.push_back(idea);
    }

    pub fn wander(&mut self, how_far: f32) -> Option<Idea> {
        let mut idea = self.queue.pop_front()?;
        idea.weight += how_far;
        self.queue.push_back(idea.clone());
        Some(idea)
    }

    pub fn focus(&mut self) {
        while self.calm < 1.0 {
            self.calm += 0.05;
        }
    }
}
"#;

const DREAM: &str = r#"use crate::mind::{Idea, Mind};

/// What happens to the day's problems overnight.
pub enum Stage {
    Light,
    Deep,
    Vivid,
}

pub fn dream(mind: &mut Mind, stage: Stage) -> Vec<Idea> {
    let mut found = Vec::new();
    let reach = match stage {
        Stage::Light => 0.1,
        Stage::Deep => 0.0,
        Stage::Vivid => 0.9,
    };
    for turn in 0..64 {
        let Some(idea) = mind.wander(reach) else {
            break;
        };
        // Keep the strange ones; they are often right.
        if idea.weight > 1.0 && turn % 3 == 0 {
            found.push(idea);
        }
    }
    found.sort_by(|a, b| b.weight.total_cmp(&a.weight));
    found.dedup_by(|a, b| a.name == b.name);
    found
}

pub fn wake(found: &[Idea]) -> Option<&Idea> {
    // The first thing remembered is the best one.
    found.first()
}

fn coffee_first() -> bool {
    true
}
"#;

const KEYWORDS: [&str; 16] = [
    "use", "pub", "struct", "impl", "fn", "let", "mut", "for", "in", "if", "match", "self", "true",
    "false", "while", "enum",
];

/// The colour of each character of a line of code.
fn colours(line: &str) -> Vec<[u8; 3]> {
    let chars: Vec<char> = line.chars().collect();
    let plain = [190, 205, 225];
    let mut out = vec![plain; chars.len()];
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            out[i..].fill([92, 128, 108]);
            break;
        }
        if c.is_alphanumeric() || c == '_' {
            let end = (i..chars.len())
                .find(|&j| !(chars[j].is_alphanumeric() || chars[j] == '_'))
                .unwrap_or(chars.len());
            let word: String = chars[i..end].iter().collect();
            let colour = if KEYWORDS.contains(&word.as_str()) {
                [110, 160, 255]
            } else if c.is_ascii_digit() {
                [240, 170, 110]
            } else if c.is_uppercase() {
                [90, 220, 200]
            } else if chars.get(end) == Some(&'(') {
                [236, 212, 130]
            } else {
                plain
            };
            out[i..end].fill(colour);
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

/// Writes the robot's screen. Letter shapes are kept once worked out.
pub struct Lettering {
    font: Font,
    shapes: HashMap<(char, u32), (Metrics, Vec<u8>)>,
}

impl Lettering {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            font: font()?,
            shapes: HashMap::new(),
        })
    }

    pub fn atlas(&self) -> (Vec<u8>, Vec<Cell>) {
        atlas(&self.font)
    }

    fn put(
        &mut self,
        out: &mut [u8],
        text: &str,
        (x, baseline): (f32, f32),
        px: f32,
        tint: &dyn Fn(usize) -> [u8; 3],
    ) -> f32 {
        let (w, h) = SCREEN;
        let mut pen = x;
        for (i, letter) in text.chars().enumerate() {
            let font = &self.font;
            let (m, coverage) = self
                .shapes
                .entry((letter, px.to_bits()))
                .or_insert_with(|| font.rasterize(letter, px));
            let colour = tint(i);
            let left = pen.round() as i32 + m.xmin;
            let top = baseline as i32 - m.ymin - m.height as i32;
            for y in 0..m.height {
                for x in 0..m.width {
                    let (tx, ty) = (left + x as i32, top + y as i32);
                    if !(0..w as i32).contains(&tx) || !(0..h as i32).contains(&ty) {
                        continue;
                    }
                    let at = (ty as usize * w + tx as usize) * 4;
                    let a = f32::from(coverage[y * m.width + x]) / 255.0;
                    for k in 0..3 {
                        let old = f32::from(out[at + k]);
                        out[at + k] = (old + (f32::from(colour[k]) - old) * a) as u8;
                    }
                }
            }
            pen += m.advance_width;
        }
        pen
    }

    /// The editor as it stands, in RGBA.
    pub fn screen(&mut self, editor: &Editor) -> Vec<u8> {
        let (w, h) = SCREEN;
        let mut out = vec![255u8; w * h * 4];
        let fill = |[l, t, r, b]: [usize; 4], c: [u8; 3], out: &mut [u8]| {
            for y in t..b {
                for x in l..r {
                    out[(y * w + x) * 4..(y * w + x) * 4 + 3].copy_from_slice(&c);
                }
            }
        };
        fill([0, 0, w, h], [12, 20, 36], &mut out);
        fill([0, 0, w, 38], [22, 32, 54], &mut out);
        fill([0, 38, 220, h], [16, 26, 45], &mut out);
        let tab = 220 + 216 * editor.file;
        fill([tab, 0, tab + 210, 38], [12, 20, 36], &mut out);
        fill([tab, 0, tab + 210, 3], [90, 190, 255], &mut out);
        fill([220, 560, w, 562], [40, 60, 92], &mut out);
        let dim = |_: usize| [110, 135, 170];
        for (i, (name, _)) in FILES.iter().enumerate() {
            let bright = |_: usize| {
                if i == editor.file {
                    [220, 232, 250]
                } else {
                    [110, 135, 170]
                }
            };
            self.put(
                &mut out,
                name,
                (244.0 + 216.0 * i as f32, 26.0),
                19.0,
                &bright,
            );
        }
        let names = [
            "NIGHT",
            " src",
            "   main.rs",
            "   solver.rs",
            "   mind.rs",
            "   dream.rs",
            "   coffee.rs",
            " tests",
            "   sync.rs",
            " Cargo.toml",
        ];
        for (i, name) in names.iter().enumerate() {
            let y = 72.0 + 28.0 * i as f32;
            if i == 3 + editor.file {
                fill(
                    [0, y as usize - 20, 220, y as usize + 8],
                    [34, 52, 84],
                    &mut out,
                );
            }
            self.put(&mut out, name, (18.0, y), 19.0, &dim);
        }

        let written: String = FILES[editor.file].1.chars().take(editor.typed).collect();
        let lines: Vec<&str> = written.split('\n').collect();
        // Scroll so that the line being written stays in view.
        let first = lines.len().saturating_sub(23);
        let mut cursor = (284.0, 62.0);
        for (i, line) in lines.iter().enumerate().skip(first) {
            let y = 62.0 + 19.4 * (i - first) as f32;
            self.put(
                &mut out,
                &format!("{:>3}", i + 1),
                (232.0, y),
                17.0,
                &|_| [66, 90, 124],
            );
            let tints = colours(line);
            cursor = (self.put(&mut out, line, (284.0, y), 18.0, &|k| tints[k]), y);
        }
        if editor.cursor_shown {
            let (cx, cy) = (cursor.0 as usize, cursor.1 as usize);
            fill(
                [cx + 2, cy - 15, cx + 11, cy + 4],
                [220, 240, 255],
                &mut out,
            );
        }
        for (i, &(line, tone)) in editor.terminal.iter().enumerate() {
            let colour = match tone {
                Tone::Command => [200, 215, 235],
                Tone::Plain => [110, 135, 170],
                Tone::Good => [110, 230, 150],
                Tone::Bad => [255, 110, 100],
            };
            self.put(
                &mut out,
                line,
                (240.0, 592.0 + 28.0 * i as f32),
                19.0,
                &|_| colour,
            );
        }
        out
    }
}

/// A rectangle of the atlas, in pixels.
#[derive(Clone, Copy)]
pub struct Cell {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

const MARGIN: usize = 18;

/// Places cells in rows, left to right.
#[derive(Default)]
struct Shelf {
    x: usize,
    y: usize,
    tall: usize,
}

impl Shelf {
    fn take(&mut self, w: usize, h: usize) -> Cell {
        if self.x + w > ATLAS.0 {
            (self.x, self.y, self.tall) = (0, self.y + self.tall, 0);
        }
        assert!(self.y + h <= ATLAS.1, "the atlas is full");
        let cell = Cell {
            x: self.x,
            y: self.y,
            w,
            h,
        };
        self.x += w;
        self.tall = self.tall.max(h);
        cell
    }
}

/// Adds a soft halo around what is in a cell.
fn glow(pixels: &mut [u8], c: Cell) {
    let radius = 7i32;
    let at = |x: usize, y: usize| (c.y + y) * ATLAS.0 + c.x + x;
    let sharp: Vec<f32> = (0..c.h)
        .flat_map(|y| (0..c.w).map(move |x| (x, y)))
        .map(|(x, y)| f32::from(pixels[at(x, y)]) / 255.0)
        .collect();
    let mut soft = sharp.clone();
    for (dx, dy) in [(1, 0), (0, 1), (1, 0), (0, 1)] {
        let from = soft.clone();
        for y in 0..c.h as i32 {
            for x in 0..c.w as i32 {
                let sum: f32 = (-radius..=radius)
                    .map(|k| (x + dx * k, y + dy * k))
                    .filter(|&(x, y)| x >= 0 && y >= 0 && x < c.w as i32 && y < c.h as i32)
                    .map(|(x, y)| from[y as usize * c.w + x as usize])
                    .sum();
                soft[y as usize * c.w + x as usize] = sum / (2 * radius + 1) as f32;
            }
        }
    }
    for y in 0..c.h {
        for x in 0..c.w {
            let i = y * c.w + x;
            let value = sharp[i].max((soft[i] * 1.6).min(0.40));
            pixels[at(x, y)] = (value * 255.0) as u8;
        }
    }
}

fn diagram(kind: usize) -> Pixmap {
    let mut map = Pixmap::new(220, 160).expect("a fixed size");
    let mut paint = Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    paint.anti_alias = true;
    let stroke = Stroke {
        width: 2.6,
        line_cap: LineCap::Round,
        ..Stroke::default()
    };
    let mut path = PathBuilder::new();
    let line = |path: &mut PathBuilder, a: (f32, f32), b: (f32, f32)| {
        path.move_to(a.0, a.1);
        path.line_to(b.0, b.1);
    };
    match kind {
        // A tree of nodes.
        0 => {
            let nodes = [
                (110., 30.),
                (60., 80.),
                (160., 80.),
                (32., 130.),
                (90., 130.),
                (160., 130.),
            ];
            for (a, b) in [(0, 1), (0, 2), (1, 3), (1, 4), (2, 5)] {
                let ((ax, ay), (bx, by)): ((f32, f32), (f32, f32)) = (nodes[a], nodes[b]);
                let d = (bx - ax).hypot(by - ay);
                let (ux, uy) = ((bx - ax) / d, (by - ay) / d);
                line(
                    &mut path,
                    (ax + ux * 13., ay + uy * 13.),
                    (bx - ux * 13., by - uy * 13.),
                );
            }
            for (x, y) in nodes {
                path.push_circle(x, y, 13.);
            }
        }
        // A flow chart with a choice and a way back.
        1 => {
            path.push_rect(Rect::from_xywh(60., 18., 80., 28.).expect("fixed"));
            line(&mut path, (100., 46.), (100., 64.));
            path.move_to(100., 64.);
            path.line_to(140., 90.);
            path.line_to(100., 116.);
            path.line_to(60., 90.);
            path.close();
            line(&mut path, (100., 116.), (100., 126.));
            path.push_rect(Rect::from_xywh(60., 126., 80., 22.).expect("fixed"));
            path.move_to(140., 90.);
            path.line_to(184., 90.);
            path.line_to(184., 32.);
            path.line_to(140., 32.);
            line(&mut path, (140., 32.), (150., 26.));
            line(&mut path, (140., 32.), (150., 38.));
        }
        // A wave on a pair of axes.
        _ => {
            line(&mut path, (24., 140.), (204., 140.));
            line(&mut path, (24., 140.), (24., 18.));
            path.move_to(24., 80.);
            for i in 1..=90 {
                let t = i as f32 / 90.0;
                path.line_to(
                    24. + 180. * t,
                    80. - 52. * (t * 14.0).sin() * (1.0 - 0.7 * t),
                );
            }
        }
    }
    if let Some(path) = path.finish() {
        map.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
    map
}

/// The ideas, in the order of the cells that are returned.
const IDEAS: [&str; crate::model::LETTERED] = [
    "e^(iπ) + 1 = 0",
    "Σ 1/n² = π²/6",
    "∫ e^(-x²) dx = √π",
    "O(n log n)",
    "∂u/∂t = α ∂²u/∂x²",
    "fn sync(&mut self)",
    "if a ≠ b { swap(a, b) }",
    "λx. x x",
    "P(A|B) = P(B|A)·P(A)/P(B)",
    "while !done {",
    "{ }",
    "=>",
];

/// The diagrams, whose cells come after the lettered ideas.
const DIAGRAMS: usize = crate::art::DIAGRAM_CELLS;

fn atlas(font: &Font) -> (Vec<u8>, Vec<Cell>) {
    let mut pixels = vec![0u8; ATLAS.0 * ATLAS.1];
    let mut shelf = Shelf::default();
    let mut cells = vec![];
    for idea in IDEAS {
        let px = 44.0;
        let long: f32 = idea
            .chars()
            .map(|c| font.metrics(c, px).advance_width)
            .sum();
        let cell = shelf.take(long.ceil() as usize + 2 * MARGIN, 62 + 2 * MARGIN);
        let at = ((cell.x + MARGIN) as f32, (cell.y + MARGIN + 46) as f32);
        write(font, idea, at, px, ATLAS, |i, a| {
            pixels[i] = pixels[i].max((a * 255.0) as u8);
        });
        glow(&mut pixels, cell);
        cells.push(cell);
    }
    for kind in 0..DIAGRAMS {
        let map = diagram(kind);
        let (w, h) = (map.width() as usize, map.height() as usize);
        let cell = shelf.take(w + 2 * MARGIN, h + 2 * MARGIN);
        for y in 0..h {
            for x in 0..w {
                pixels[(cell.y + MARGIN + y) * ATLAS.0 + cell.x + MARGIN + x] =
                    map.data()[(y * w + x) * 4 + 3];
            }
        }
        glow(&mut pixels, cell);
        cells.push(cell);
    }
    // The owl's call comes last.
    let (call, px) = ("hoo", 44.0);
    let long: f32 = call
        .chars()
        .map(|c| font.metrics(c, px).advance_width)
        .sum();
    let cell = shelf.take(long.ceil() as usize + 2 * MARGIN, 62 + 2 * MARGIN);
    let at = ((cell.x + MARGIN) as f32, (cell.y + MARGIN + 46) as f32);
    write(font, call, at, px, ATLAS, |i, a| {
        pixels[i] = pixels[i].max((a * 255.0) as u8);
    });
    glow(&mut pixels, cell);
    cells.push(cell);
    (pixels, cells)
}
