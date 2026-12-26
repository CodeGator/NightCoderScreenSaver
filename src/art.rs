//! The painted layers: the room with its window, and the shapes of everything in front of it.
//!
//! Positions are in screen heights from the middle of the screen, y down.

use crate::model::Layout;
use tiny_skia::*;

/// The monitor's glass: left, top, right, bottom.
pub const GLASS: [f32; 4] = [-0.29, -0.31, 0.49, 0.129];
/// The height of the desk's far edge, where things stand on it: level with the robot's hands.
const DESK: f32 = 0.255;
/// The middle of the mug where it stands.
pub const MUG: [f32; 2] = [0.6025, DESK - 0.035];
/// The number of diagrams among the ideas.
pub const DIAGRAM_CELLS: usize = 3;

/// The window's glass: on the left, or on the right when the room is turned about.
pub fn window(mirrored: bool) -> [f32; 4] {
    if mirrored {
        [0.57, -0.40, 0.90, 0.06]
    } else {
        [-0.80, -0.40, -0.43, 0.06]
    }
}
/// The middle of the robot's head.
pub const HEAD: [f32; 2] = [0.02, -0.005];

pub struct Layers {
    /// What is far away: wall and window.
    pub room: Vec<u8>,
    /// Coverage of the desk things (red), the chair (green) and the trees outside (blue).
    pub front: Vec<u8>,
    /// Coverage of the robot's painted parts that move apart: body, head and left forearm.
    pub robot: Vec<u8>,
    /// The seams of the same four parts.
    pub seams: Vec<u8>,
}

fn rand(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed >> 8) as f32 / 16_777_216.0
}

fn paint(r: u8, g: u8, b: u8, a: u8) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(r, g, b, a);
    p.anti_alias = true;
    p
}

struct Canvas {
    map: Pixmap,
    to_pixels: Transform,
}

impl Canvas {
    fn new(width: u32, height: u32, layout: Layout) -> Self {
        let h = height as f32;
        let s = h * layout.scale;
        let [x, y] = layout.offset;
        Self {
            map: Pixmap::new(width, height).expect("a screen has a size"),
            to_pixels: Transform::from_row(
                s,
                0.0,
                0.0,
                s,
                width as f32 / 2.0 + x * h,
                h / 2.0 + y * h,
            ),
        }
    }

    fn fill(&mut self, path: Option<Path>, p: &Paint) {
        if let Some(path) = path {
            self.map
                .fill_path(&path, p, FillRule::Winding, self.to_pixels, None);
        }
    }

    fn line(&mut self, path: Option<Path>, width: f32, p: &Paint) {
        if let Some(path) = path {
            let stroke = Stroke {
                width,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Stroke::default()
            };
            self.map
                .stroke_path(&path, p, &stroke, self.to_pixels, None);
        }
    }

    fn rect(&mut self, [l, t, r, b]: [f32; 4], p: &Paint) {
        self.fill(Rect::from_ltrb(l, t, r, b).map(PathBuilder::from_rect), p);
    }

    fn oval(&mut self, [l, t, r, b]: [f32; 4], p: &Paint) {
        self.fill(
            Rect::from_ltrb(l, t, r, b).and_then(PathBuilder::from_oval),
            p,
        );
    }
}

fn rounded([l, t, r, b]: [f32; 4], k: f32) -> Option<Path> {
    let mut path = PathBuilder::new();
    path.move_to(l + k, t);
    path.line_to(r - k, t);
    path.quad_to(r, t, r, t + k);
    path.line_to(r, b - k);
    path.quad_to(r, b, r - k, b);
    path.line_to(l + k, b);
    path.quad_to(l, b, l, b - k);
    path.line_to(l, t + k);
    path.quad_to(l, t, l + k, t);
    path.close();
    path.finish()
}

/// A crooked branch that forks, thinning as it goes.
fn branch(c: &mut Canvas, from: (f32, f32), angle: f32, length: f32, width: f32, seed: &mut u32) {
    let mut at = from;
    let mut heading = angle;
    for part in 0..3 {
        heading += (rand(seed) - 0.5) * 0.9;
        let next = (
            at.0 + heading.cos() * length / 3.0,
            at.1 + heading.sin() * length / 3.0,
        );
        let mut path = PathBuilder::new();
        path.move_to(at.0, at.1);
        path.line_to(next.0, next.1);
        c.line(
            path.finish(),
            width * (1.0 - 0.18 * part as f32),
            &paint(3, 6, 11, 255),
        );
        at = next;
        if width > 0.0022 && part > 0 {
            let side = if rand(seed) > 0.5 { 1.0 } else { -1.0 };
            let turn = heading + side * (0.6 + 0.6 * rand(seed));
            branch(c, at, turn, length * 0.62, width * 0.52, seed);
        }
    }
    if width > 0.0022 {
        let turn = heading + (rand(seed) - 0.5) * 0.8;
        branch(c, at, turn, length * 0.72, width * 0.55, seed);
    }
}

/// The two bare, bent trees close to the window, and the limb where the owl sits.
fn trees(c: &mut Canvas, mirrored: bool) {
    let dx = window(mirrored)[0] - window(false)[0];
    branch(c, (dx - 0.755, 0.08), -1.50, 0.20, 0.030, &mut 9137);
    branch(c, (dx - 0.445, 0.09), -1.95, 0.15, 0.019, &mut 5521);
    branch(c, (dx - 0.72, -0.08), -0.45, 0.13, 0.010, &mut 311);
    // The limb thins as it leaves the trunk and turns up at its end, with a twig or two.
    let mut limb = |points: &[(f32, f32, f32)]| {
        for pair in points.windows(2) {
            let ((ax, ay, wide), (bx, by, narrow)) = (pair[0], pair[1]);
            for step in 0..4 {
                let (from, to) = (step as f32 / 4.0, (step + 1) as f32 / 4.0);
                let mut path = PathBuilder::new();
                path.move_to(dx + ax + (bx - ax) * from, ay + (by - ay) * from);
                path.line_to(dx + ax + (bx - ax) * to, ay + (by - ay) * to);
                let width = wide + (narrow - wide) * from;
                c.line(path.finish(), width, &paint(3, 6, 11, 255));
            }
        }
    };
    limb(&[
        (-0.750, 0.000, 0.016),
        (-0.728, -0.021, 0.012),
        (-0.700, -0.028, 0.0095),
        (-0.672, -0.030, 0.0075),
        (-0.650, -0.040, 0.0055),
        (-0.636, -0.057, 0.0038),
        (-0.631, -0.078, 0.0018),
    ]);
    limb(&[
        (-0.662, -0.034, 0.0040),
        (-0.646, -0.027, 0.0028),
        (-0.624, -0.029, 0.0014),
    ]);
    limb(&[
        (-0.640, -0.051, 0.0030),
        (-0.624, -0.056, 0.0022),
        (-0.616, -0.068, 0.0012),
    ]);
}

fn room(width: u32, height: u32, layout: Layout) -> Vec<u8> {
    let mut c = Canvas::new(width, height, layout);
    c.map.fill(Color::from_rgba8(8, 10, 17, 255));

    // The night outside, with a moon low enough to be behind the branches.
    let glass = window(layout.mirrored);
    let [l, t, r, b] = glass;
    // How far the window has moved from where it was drawn.
    let dx = l - window(false)[0];
    let mut sky = paint(0, 0, 0, 255);
    sky.shader = LinearGradient::new(
        Point::from_xy(0.0, t),
        Point::from_xy(0.0, b),
        vec![
            GradientStop::new(0.0, Color::from_rgba8(14, 24, 48, 255)),
            GradientStop::new(1.0, Color::from_rgba8(46, 66, 96, 255)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    )
    .expect("two stops make a gradient");
    c.rect(glass, &sky);

    let mut outdoors = Canvas::new(width, height, layout);
    let moon = (dx - 0.545, -0.27);
    for (radius, alpha) in [(0.115, 10), (0.075, 16), (0.052, 28)] {
        outdoors.fill(
            PathBuilder::from_circle(moon.0, moon.1, radius),
            &paint(170, 190, 225, alpha),
        );
    }
    outdoors.fill(
        PathBuilder::from_circle(moon.0, moon.1, 0.038),
        &paint(222, 230, 240, 255),
    );
    for (x, y, size) in [
        (-0.012, -0.008, 0.010),
        (0.010, 0.012, 0.007),
        (0.014, -0.016, 0.005),
    ] {
        outdoors.fill(
            PathBuilder::from_circle(moon.0 + x, moon.1 + y, size),
            &paint(196, 206, 222, 255),
        );
    }
    // A far line of pointed trees.
    let mut seed = 77;
    let mut x = l;
    while x < r + 0.03 {
        let tall = 0.07 + 0.11 * rand(&mut seed);
        let wide = 0.018 + 0.016 * rand(&mut seed);
        let mut path = PathBuilder::new();
        path.move_to(x, b - tall);
        for step in 1..=4 {
            let f = step as f32 / 4.0;
            path.line_to(x + wide * f * 1.5, b - tall * (1.0 - f));
            path.line_to(x + wide * f * 0.7, b - tall * (1.0 - f) - 0.004);
        }
        for step in (1..=4).rev() {
            let f = step as f32 / 4.0;
            path.line_to(x - wide * f * 0.7, b - tall * (1.0 - f) - 0.004);
            path.line_to(x - wide * f * 1.5, b - tall * (1.0 - f));
        }
        path.close();
        outdoors.fill(path.finish(), &paint(12, 20, 34, 255));
        x += 0.024 + 0.02 * rand(&mut seed);
    }
    let mut clip = Mask::new(width, height).expect("a screen has a size");
    clip.fill_path(
        &PathBuilder::from_rect(Rect::from_ltrb(l, t, r, b).expect("the window has a size")),
        FillRule::Winding,
        true,
        c.to_pixels,
    );
    c.map.draw_pixmap(
        0,
        0,
        outdoors.map.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        Some(&clip),
    );

    // The frame, its crossbars and the sill.
    let wood = paint(16, 17, 25, 255);
    for bar in [
        [l - 0.018, t - 0.018, r + 0.018, t],
        [l - 0.018, b, r + 0.018, b + 0.018],
        [l - 0.018, t, l, b],
        [r, t, r + 0.018, b],
        [(l + r) / 2.0 - 0.005, t, (l + r) / 2.0 + 0.005, b],
        [l, -0.175, r, -0.165],
    ] {
        c.rect(bar, &wood);
    }
    c.rect(
        [l - 0.035, b + 0.016, r + 0.035, b + 0.034],
        &paint(24, 27, 40, 255),
    );

    // A shelf of books on the other side of the room.
    let mut seed = 4021;
    let shelf = if layout.mirrored { -1.29 } else { 0.0 };
    let mut x = shelf + 0.62;
    while x < shelf + 0.84 {
        let wide = 0.012 + 0.016 * rand(&mut seed);
        let tall = 0.07 + 0.045 * rand(&mut seed);
        let shade = 15 + (10.0 * rand(&mut seed)) as u8;
        c.rect(
            [x, -0.22 - tall, x + wide, -0.22],
            &paint(shade, shade - 2, shade + 9, 255),
        );
        x += wide + 0.003;
    }
    c.rect(
        [shelf + 0.60, -0.22, shelf + 0.87, -0.205],
        &paint(22, 22, 32, 255),
    );
    c.map.take()
}

fn desk_things(c: &mut Canvas) {
    let p = paint(255, 255, 255, 255);
    // The monitor, its neck and its foot.
    let [l, t, r, b] = GLASS;
    c.fill(
        rounded([l - 0.016, t - 0.016, r + 0.016, b + 0.030], 0.014),
        &p,
    );
    c.rect([0.075, b + 0.02, 0.125, DESK - 0.008], &p);
    c.fill(rounded([0.02, DESK - 0.014, 0.18, DESK + 0.006], 0.008), &p);
    // The desk: its top, front edge and legs.
    c.rect([-0.66, DESK, 0.74, DESK + 0.063], &p);
    c.rect([-0.62, DESK + 0.058, -0.585, 0.52], &p);
    c.rect([0.665, DESK + 0.058, 0.70, 0.52], &p);
    // A tower computer under the desk.
    c.fill(rounded([0.47, 0.365, 0.59, 0.505], 0.008), &p);
    // Keyboard and mouse.
    c.fill(
        rounded([-0.25, DESK - 0.013, 0.29, DESK + 0.004], 0.006),
        &p,
    );
    c.oval([0.32, DESK - 0.015, 0.365, DESK + 0.006], &p);
    // A few books.
    c.fill(
        rounded([-0.52, DESK - 0.024, -0.36, DESK + 0.002], 0.003),
        &p,
    );
    c.fill(
        rounded([-0.505, DESK - 0.048, -0.372, DESK - 0.023], 0.003),
        &p,
    );
    c.fill(
        rounded([-0.515, DESK - 0.069, -0.385, DESK - 0.047], 0.003),
        &p,
    );
}

/// Where the robot's parts are, for drawing both its shape and the seams on it.
const SHOULDER: (f32, f32) = (0.168, 0.168);
const ELBOW: (f32, f32) = (0.288, 0.345);
const WRIST: (f32, f32) = (0.178, 0.270);

fn segment(c: &mut Canvas, a: (f32, f32), b: (f32, f32), width: f32, p: &Paint) {
    let mut path = PathBuilder::new();
    path.move_to(a.0, a.1);
    path.line_to(b.0, b.1);
    c.line(path.finish(), width, p);
}

/// A point part of the way from `a` to `b`.
fn part(a: (f32, f32), b: (f32, f32), f: f32) -> (f32, f32) {
    (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)
}

fn head(c: &mut Canvas) {
    let p = paint(255, 255, 255, 255);
    let [x, y] = HEAD;
    // A squarish head with round ear pieces and one antenna.
    c.fill(
        rounded([x - 0.072, y - 0.074, x + 0.072, y + 0.064], 0.034),
        &p,
    );
    for side in [-1.0f32, 1.0] {
        let ear = x + side * 0.078;
        c.fill(
            rounded([ear - 0.013, y - 0.028, ear + 0.013, y + 0.022], 0.008),
            &p,
        );
    }
    c.fill(
        rounded([x - 0.022, y - 0.085, x + 0.022, y - 0.068], 0.006),
        &p,
    );
    segment(c, (x, y - 0.080), (x, y - 0.116), 0.006, &p);
    c.fill(PathBuilder::from_circle(x, y - 0.122, 0.010), &p);
    // A neck of stacked rings on a thin column.
    c.rect([x - 0.018, y + 0.060, x + 0.018, y + 0.125], &p);
    for i in 0..3 {
        let top = y + 0.069 + 0.015 * i as f32;
        c.fill(rounded([x - 0.033, top, x + 0.033, top + 0.010], 0.004), &p);
    }
}

/// The chest, the upper arms and the elbows.
fn body(c: &mut Canvas) {
    let p = paint(255, 255, 255, 255);
    let [x, y] = HEAD;
    // The back of the chest, narrowing to the waist.
    let mut body = PathBuilder::new();
    body.move_to(x - 0.105, y + 0.116);
    body.quad_to(x, y + 0.102, x + 0.105, y + 0.116);
    body.quad_to(x + 0.158, y + 0.126, x + 0.152, y + 0.180);
    body.line_to(x + 0.108, y + 0.330);
    body.line_to(x + 0.080, y + 0.350);
    body.line_to(x + 0.092, y + 0.412);
    body.line_to(x - 0.092, y + 0.412);
    body.line_to(x - 0.080, y + 0.350);
    body.line_to(x - 0.108, y + 0.330);
    body.line_to(x - 0.152, y + 0.180);
    body.quad_to(x - 0.158, y + 0.126, x - 0.105, y + 0.116);
    body.close();
    c.fill(body.finish(), &p);
    // Jointed arms and three-fingered hands.
    // The right arm reaches for the coffee, so only its shoulder is painted here.
    for side in [-1.0f32, 1.0] {
        let at = |(dx, dy): (f32, f32)| (x + side * dx, y + dy);
        let (shoulder, elbow) = (at(SHOULDER), at(ELBOW));
        c.fill(PathBuilder::from_circle(shoulder.0, shoulder.1, 0.037), &p);
        if side > 0.0 {
            continue;
        }
        segment(c, shoulder, elbow, 0.022, &p);
        segment(
            c,
            part(shoulder, elbow, 0.30),
            part(shoulder, elbow, 0.74),
            0.044,
            &p,
        );
        c.fill(PathBuilder::from_circle(elbow.0, elbow.1, 0.026), &p);
    }
}

/// A forearm and its hand; `side` is -1 for the left.
fn forearm(c: &mut Canvas, side: f32) {
    let p = paint(255, 255, 255, 255);
    let [x, y] = HEAD;
    {
        let at = |(dx, dy): (f32, f32)| (x + side * dx, y + dy);
        let (elbow, wrist) = (at(ELBOW), at(WRIST));
        segment(c, elbow, wrist, 0.020, &p);
        segment(
            c,
            part(elbow, wrist, 0.24),
            part(elbow, wrist, 0.80),
            0.050,
            &p,
        );
        c.fill(PathBuilder::from_circle(wrist.0, wrist.1, 0.014), &p);
        let hand = (wrist.0 - side * 0.006, wrist.1 - 0.018);
        c.fill(
            rounded(
                [
                    hand.0 - 0.022,
                    hand.1 - 0.010,
                    hand.0 + 0.022,
                    hand.1 + 0.012,
                ],
                0.007,
            ),
            &p,
        );
        for finger in -1..=1 {
            let base = (hand.0 + 0.015 * finger as f32, hand.1 - 0.006);
            let knuckle = (base.0 - side * 0.002, base.1 - 0.014);
            segment(c, base, knuckle, 0.010, &p);
            segment(
                c,
                knuckle,
                (knuckle.0 - side * 0.006, knuckle.1 - 0.008),
                0.008,
                &p,
            );
        }
    }
}

/// Panel lines, rivets and vents on the head.
fn head_seams(c: &mut Canvas) {
    let p = paint(255, 255, 255, 255);
    let [x, y] = HEAD;
    c.line(
        rounded([x - 0.050, y - 0.052, x + 0.050, y + 0.040], 0.018),
        0.0028,
        &p,
    );
    for i in 0..3 {
        let at = y + 0.004 + 0.011 * i as f32;
        segment(c, (x - 0.022, at), (x + 0.022, at), 0.0034, &p);
    }
    for (dx, dy) in [
        (-0.038, -0.040),
        (0.038, -0.040),
        (-0.038, 0.028),
        (0.038, 0.028),
    ] {
        c.fill(PathBuilder::from_circle(x + dx, y + dy, 0.0036), &p);
    }
}

/// The back plate, the spine below it, the waist and the joints.
fn body_seams(c: &mut Canvas) {
    let p = paint(255, 255, 255, 255);
    let [x, y] = HEAD;
    c.line(
        rounded([x - 0.082, y + 0.135, x + 0.082, y + 0.222], 0.018),
        0.0030,
        &p,
    );
    segment(
        c,
        (x - 0.132, y + 0.255),
        (x + 0.132, y + 0.255),
        0.0030,
        &p,
    );
    segment(
        c,
        (x - 0.080, y + 0.348),
        (x + 0.080, y + 0.348),
        0.0040,
        &p,
    );
    for (dx, dy) in [
        (-0.068, 0.149),
        (0.068, 0.149),
        (-0.068, 0.208),
        (0.068, 0.208),
    ] {
        c.fill(PathBuilder::from_circle(x + dx, y + dy, 0.0040), &p);
    }
    for side in [-1.0f32, 1.0] {
        for ((dx, dy), radius) in [(SHOULDER, 0.020), (ELBOW, 0.012)] {
            if side > 0.0 && radius < 0.015 {
                continue;
            }
            c.line(
                PathBuilder::from_circle(x + side * dx, y + dy, radius),
                0.0030,
                &p,
            );
        }
    }
}

fn chair(c: &mut Canvas) {
    let p = paint(255, 255, 255, 255);
    let x = HEAD[0];
    c.fill(rounded([x - 0.112, 0.262, x + 0.112, 0.418], 0.045), &p);
    c.rect([x - 0.016, 0.40, x + 0.016, 0.475], &p);
    c.fill(rounded([x - 0.155, 0.395, x + 0.155, 0.425], 0.014), &p);
    for (to, down) in [(-0.14, 0.495), (-0.06, 0.505), (0.06, 0.505), (0.14, 0.495)] {
        let mut path = PathBuilder::new();
        path.move_to(x, 0.462);
        path.line_to(x + to, down);
        c.line(path.finish(), 0.014, &p);
    }
}

pub fn layers(width: u32, height: u32, layout: Layout) -> Layers {
    let draw = |shapes: &dyn Fn(&mut Canvas)| {
        let mut c = Canvas::new(width, height, layout);
        shapes(&mut c);
        c.map.take()
    };
    // Puts the coverage of up to four drawings into the four channels of one picture.
    let pack = |drawings: [Option<Vec<u8>>; 4]| {
        let mut out = vec![0u8; (width * height * 4) as usize];
        for (channel, drawing) in drawings.iter().enumerate() {
            if let Some(drawing) = drawing {
                for (i, pixel) in out.chunks_mut(4).enumerate() {
                    pixel[channel] = drawing[i * 4 + 3];
                }
            }
        }
        out
    };
    Layers {
        room: room(width, height, layout),
        front: pack([
            Some(draw(&desk_things)),
            Some(draw(&chair)),
            Some(draw(&|c| trees(c, layout.mirrored))),
            None,
        ]),
        robot: pack([
            Some(draw(&body)),
            Some(draw(&head)),
            Some(draw(&|c| forearm(c, -1.0))),
            None,
        ]),
        seams: pack([Some(draw(&body_seams)), Some(draw(&head_seams)), None, None]),
    }
}
