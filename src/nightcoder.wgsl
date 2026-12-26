// A late night at the keyboard, seen from behind.
// Positions are in screen heights from the middle of the screen, y down.

struct Uniforms {
    // Width, height, time, and how close the two minds are, from 0 to 1.
    view: vec4f,
    glass: vec4f,
    // Head x and y, number of thoughts, flash.
    head: vec4f,
    // Offset x and y, scale, light.
    place: vec4f,
    // Head ring, screen ring, head tilt, head bob.
    rings: vec4f,
    // Antenna, left hand, right hand, charge.
    limbs: vec4f,
    window: vec4f,
    // Right elbow and wrist.
    arm: vec4f,
    // Mug x and y, its tilt, and how strongly it steams.
    mug: vec4f,
    // The way the right hand points.
    grip: vec4f,
    // Cloud, rain, snow, lightning.
    weather: vec4f,
    // Fog, wind, where the lightning strikes.
    air: vec4f,
    // Owl x and y, whether it is there, how open its eyes are.
    owl: vec4f,
    // Wings, turn of the face, puff.
    owl_pose: vec4f,
}

struct Sprite {
    centre: vec2f,
    half: vec2f,
    uv0: vec2f,
    uv1: vec2f,
    colour: vec4f,
    // Angle, depth (negative is behind the robot), and two spare.
    turn: vec4f,
}

@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var<storage, read> sprites: array<Sprite>;
@group(0) @binding(2) var smooth_sampler: sampler;
@group(0) @binding(3) var room: texture_2d<f32>;
@group(0) @binding(4) var front: texture_2d<f32>;
@group(0) @binding(5) var parts: texture_2d<f32>;
@group(0) @binding(6) var lines: texture_2d<f32>;
@group(0) @binding(7) var screen: texture_2d<f32>;
@group(0) @binding(8) var ideas: texture_2d<f32>;

const GLOW = vec3f(0.26, 0.50, 0.95);

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(uv * 2.0 - 1.0, 0.0, 1.0);
}

fn hash(p: vec2f) -> f32 {
    var q = vec2u(vec2i(p * 7.0) + 4096);
    q = q * vec2u(1597334677u, 3812015801u);
    let n = (q.x ^ q.y) * 1597334677u;
    return f32(n >> 8u) / 16777216.0;
}

fn noise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = smoothstep(vec2f(0.0), vec2f(1.0), p - i);
    return mix(mix(hash(i), hash(i + vec2f(1.0, 0.0)), f.x),
               mix(hash(i + vec2f(0.0, 1.0)), hash(i + vec2f(1.0, 1.0)), f.x), f.y);
}

// Where a point of the scene is in the painted layers.
fn spot(p: vec2f) -> vec2f {
    let s = p * u.place.z + u.place.xy;
    return s * vec2f(u.view.y / u.view.x, 1.0) + 0.5;
}

// Desk things (x) and chair (y).
fn cover(p: vec2f) -> vec2f {
    return textureSampleLevel(front, smooth_sampler, spot(p), 0.0).rg;
}

fn turned(p: vec2f, pivot: vec2f, a: f32) -> vec2f {
    let d = p - pivot;
    return pivot + vec2f(cos(a) * d.x - sin(a) * d.y, sin(a) * d.x + cos(a) * d.y);
}

// Where to look in the painted head for what is at `p`, as it tilts, bobs and twitches.
fn on_head(p: vec2f) -> vec2f {
    var q = turned(p - vec2f(0.0, u.rings.w), u.head.xy + vec2f(0.0, 0.085), -u.rings.z);
    let up = clamp((u.head.y - 0.074 - q.y) / 0.05, 0.0, 1.0);
    q.x -= u.limbs.x * up * up;
    return q;
}

// Likewise for a forearm, which swings about its elbow.
fn on_arm(p: vec2f, side: f32, swing: f32) -> vec2f {
    return turned(p, u.head.xy + vec2f(side * 0.288, 0.345), -side * swing);
}

// Coverage of the robot's painted parts at once, in one picture or the other.
fn pieces(picture: texture_2d<f32>, p: vec2f) -> f32 {
    let body = textureSampleLevel(picture, smooth_sampler, spot(p), 0.0).r;
    let top = textureSampleLevel(picture, smooth_sampler, spot(on_head(p)), 0.0).g;
    let left = textureSampleLevel(picture, smooth_sampler, spot(on_arm(p, -1.0, u.limbs.y)), 0.0).b;
    return max(max(body, top), left);
}

fn seams(p: vec2f) -> f32 {
    let body = textureSampleLevel(lines, smooth_sampler, spot(p), 0.0).r;
    let top = textureSampleLevel(lines, smooth_sampler, spot(on_head(p)), 0.0).g;
    return max(body, top);
}

// Distances to the shapes of the movable things; below zero is inside.
fn capsule(p: vec2f, a: vec2f, b: vec2f, r: f32) -> f32 {
    let pa = p - a;
    let ba = b - a;
    return length(pa - ba * clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0)) - r;
}

// A telescoping limb: a thin rod from joint to joint, inside a thicker sleeve.
fn limb(p: vec2f, a: vec2f, b: vec2f, rod: f32, sleeve: f32, near: f32, far: f32) -> f32 {
    let long = length(b - a);
    let way = (b - a) / max(long, 1e-4);
    return min(
        capsule(p, a, b, rod),
        capsule(p, a + way * min(near, long * 0.3), a + way * min(far, long * 0.8), sleeve));
}

fn upper_arm(p: vec2f) -> f32 {
    let joint = u.head.xy + vec2f(0.168, 0.168);
    // The rod starts outside the ring of the shoulder joint.
    let shoulder = joint + normalize(u.arm.xy - joint) * 0.024;
    return min(
        limb(p, shoulder, u.arm.xy, 0.011, 0.022, 0.036, 0.124),
        length(p - u.arm.xy) - 0.026);
}

// The forearm and the three-fingered hand.
fn forearm(p: vec2f) -> f32 {
    let elbow = u.arm.xy;
    let wrist = u.arm.zw;
    let way = u.grip.xy;
    let side = vec2f(-way.y, way.x);
    var d = min(limb(p, elbow, wrist, 0.010, 0.025, 0.032, 0.106), length(p - wrist) - 0.014);
    let palm = wrist + way * 0.019;
    d = min(d, capsule(p, palm - side * 0.012, palm + side * 0.012, 0.011));
    for (var k = -1; k <= 1; k++) {
        let base = palm + side * 0.015 * f32(k) + way * 0.006;
        let knuckle = base + way * 0.014;
        d = min(d, capsule(p, base, knuckle, 0.005));
        d = min(d, capsule(p, knuckle, knuckle + way * 0.008 - side * 0.003, 0.004));
    }
    return d;
}

fn mug(p: vec2f) -> f32 {
    let q = turned(p, u.mug.xy, -u.mug.z) - u.mug.xy;
    let body = length(max(abs(q) - vec2f(0.0175, 0.0275), vec2f(0.0))) - 0.010;
    let handle = max(abs(length(q - vec2f(0.028, -0.002)) - 0.019) - 0.005, 0.0275 - q.x);
    return min(body, handle);
}

// How much of a pixel a shape covers.
fn solid(d: f32) -> f32 {
    let pixel = 1.0 / (u.view.y * u.place.z);
    return clamp(0.5 - d / pixel, 0.0, 1.0);
}

// Light along the edge of a shape that faces the monitor, from how its distance changes that way.
fn edge(d: f32, ahead: f32) -> f32 {
    let facing = clamp((ahead - d) / 0.003, 0.0, 1.0);
    return exp(d / 0.0030) * facing + 0.20 * exp(d / 0.012) * facing;
}

fn oval(p: vec2f, radii: vec2f) -> f32 {
    return (length(p / radii) - 1.0) * min(radii.x, radii.y);
}

// The owl, facing into the room, with `p` measured from its middle.
fn owl(col: vec3f, p: vec2f) -> vec3f {
    let flap = u.owl_pose.x;
    let turn = u.owl_pose.y;
    let puff = 1.0 + 0.12 * u.owl_pose.z;
    let head = p - vec2f(0.004 * turn, -0.020);
    var d = oval(p - vec2f(0.0, 0.006), vec2f(0.021, 0.028) * puff);
    d = min(d, oval(head, vec2f(0.022, 0.018) * puff));
    for (var k = 0; k < 2; k++) {
        let side = f32(k * 2 - 1);
        // Ear tufts.
        d = min(d, capsule(head, vec2f(side * 0.012, -0.012), vec2f(side * 0.020, -0.027), 0.0035));
        // Wings: folded at its sides, or beating.
        if (flap > 0.0) {
            let root = vec2f(side * 0.014, -0.002);
            let tip = vec2f(side * 0.066, 0.018 - 0.052 * flap);
            d = min(d, capsule(p, root, tip, 0.008));
            d = min(d, capsule(p, root + vec2f(0.0, 0.010), mix(root, tip, 0.75) + vec2f(0.0, 0.012), 0.007));
        }
    }
    let lit = vec2f(0.0030, 0.0);
    let toward_room = select(-lit, lit, u.glass.x > p.x + u.owl.x);
    let moonlit = clamp((oval(p + toward_room - vec2f(0.0, 0.006), vec2f(0.021, 0.028)) - d) / 0.003, 0.0, 1.0);
    let feathers = 0.75 + 0.5 * noise((p + 1.0) * vec2f(380.0, 190.0));
    let breast = 1.0 - smoothstep(-0.002, 0.004, oval(p - vec2f(0.0, 0.012), vec2f(0.013, 0.017)));
    var coat = vec3f(0.070, 0.052, 0.050) * feathers + vec3f(0.050, 0.040, 0.032) * breast * feathers;
    coat += vec3f(0.16, 0.20, 0.30) * moonlit;
    var out = mix(col, coat, solid(d));
    // The face, its eyes and beak.
    let face = head - vec2f(0.007 * turn, 0.0);
    for (var k = 0; k < 2; k++) {
        let side = f32(k * 2 - 1);
        let eye = face - vec2f(side * 0.0090, -0.001);
        out = mix(out, vec3f(0.105, 0.082, 0.070), solid(length(eye) - 0.0098));
        let open = max(u.owl.w, 0.08);
        let iris = oval(eye, vec2f(0.0062, 0.0062 * open));
        out = mix(out, vec3f(1.0, 0.76, 0.16), solid(iris));
        out = mix(out, vec3f(0.02, 0.01, 0.0), solid(max(iris, length(eye) - 0.0028)));
        out += vec3f(1.0, 0.70, 0.15) * exp(-length(eye) / 0.006) * 0.10 * open;
    }
    out = mix(out, vec3f(0.55, 0.36, 0.12), solid(capsule(face, vec2f(0.0, 0.004), vec2f(0.0, 0.010), 0.0022)));
    // Its feet over the branch.
    if (flap == 0.0) {
        for (var k = 0; k < 2; k++) {
            let foot = vec2f(f32(k * 2 - 1) * 0.008, 0.033);
            out = mix(out, vec3f(0.30, 0.22, 0.12), solid(capsule(p, foot, foot + vec2f(0.0, 0.006), 0.0028)));
        }
    }
    return out;
}

// Falling drops or flakes, as brightness.
fn falling(p: vec2f, t: f32) -> vec2f {
    var rain = 0.0;
    var snow = 0.0;
    if (u.weather.y > 0.0) {
        for (var k = 0; k < 2; k++) {
            let wide = 0.0085 + 0.004 * f32(k);
            let x = p.x + p.y * (0.16 + 0.30 * u.air.y) + 0.37 * f32(k);
            let column = floor(x / wide);
            let h = hash(vec2f(column, f32(k) * 13.0));
            let fall = fract(p.y * 5.0 - t * (3.2 + h) + hash(vec2f(column + 91.0, f32(k) + 5.0)));
            let across = abs(fract(x / wide) - 0.5) * wide;
            rain += step(fall, 0.22) * (fall / 0.22) * exp(-across * across / 0.0000007) * (0.6 - 0.2 * f32(k));
        }
    }
    if (u.weather.z > 0.0) {
        for (var k = 0; k < 3; k++) {
            let size = 0.022 + 0.010 * f32(k);
            var q = p + vec2f(0.008 * sin(t * 0.7 + p.y * 17.0 + f32(k) * 2.0), -t * (0.022 + 0.012 * f32(k)));
            q.x += t * 0.006 + f32(k) * 0.31;
            let cell = floor(q / size);
            let h = hash(cell + f32(k) * 29.0);
            let at = (cell + 0.25 + 0.5 * vec2f(h, fract(h * 57.0))) * size;
            let r = 0.0012 + 0.0009 * f32(k);
            snow += (1.0 - smoothstep(r * 0.4, r, length(q - at))) * step(0.35, fract(h * 13.0));
        }
    }
    return vec2f(rain * u.weather.y, snow);
}

// What goes on beyond the glass, over the painted night.
fn outdoors(painted: vec3f, p: vec2f, sway: f32, t: f32) -> vec3f {
    let w = u.window;
    var col = painted;
    // Trees are dark, so what is done to the sky leaves them be.
    let sky = smoothstep(0.030, 0.085, dot(col, vec3f(0.3, 0.5, 0.2)));
    // Cloud drifts steadily one way, in long soft banks.
    let drift = vec2f(t * (0.006 + 0.012 * u.air.y), 0.0);
    let q = p + drift;
    let billow = noise(q * vec2f(6.0, 15.0)) * 0.62 + noise(q * vec2f(13.0, 31.0) + 7.0) * 0.28
        + noise(q * vec2f(29.0, 63.0) + 19.0) * 0.10;
    let cover = u.weather.x * smoothstep(0.25, 0.85, billow + 0.2 * u.weather.x);
    let overcast = vec3f(0.070, 0.088, 0.125) + vec3f(0.055, 0.065, 0.085) * billow;
    col = mix(col, overcast, cover * sky);
    // Lightning.
    let bolt = u.weather.w;
    if (bolt > 0.0) {
        col += vec3f(0.42, 0.50, 0.72) * bolt * sky * (0.6 + 0.6 * billow);
        let x = mix(w.x, w.z, u.air.z) + 0.050 * (noise(vec2f(p.y * 22.0, u.air.z * 90.0)) - 0.5)
            + 0.016 * (noise(vec2f(p.y * 90.0, 3.0)) - 0.5);
        let d = abs(p.x - x);
        let reach = 1.0 - smoothstep(-0.10, 0.0, p.y);
        col += vec3f(0.8, 0.85, 1.0) * (exp(-d * d / 0.000003) + 0.3 * exp(-d / 0.012)) * bolt * reach * sky;
    }
    // Only the near trees, and whoever sits in them, move with the wind.
    let bare = textureSampleLevel(front, smooth_sampler, spot(p + vec2f(sway, 0.0)), 0.0).b;
    col = mix(col, vec3f(0.012, 0.023, 0.043), bare);
    if (u.owl.z > 0.0) {
        col = owl(col, p + vec2f(sway, 0.0) - u.owl.xy);
    }
    let fog = u.air.x * smoothstep(w.y + 0.12, w.w, p.y) * (0.82 + 0.18 * noise((p + drift * 0.6) * vec2f(5.0, 14.0)));
    col = mix(col, vec3f(0.19, 0.23, 0.30), fog * 0.85);
    let drops = falling(p, t);
    col += vec3f(0.30, 0.38, 0.52) * drops.x;
    col = mix(col, vec3f(0.78, 0.82, 0.90), clamp(drops.y, 0.0, 1.0) * 0.8);
    return col;
}

// Distance outside a box.
fn outside(p: vec2f, b: vec4f) -> f32 {
    return length(max(max(b.xy - p, p - b.zw), vec2f(0.0)));
}

// The way from a point to the monitor.
fn toward(p: vec2f) -> vec2f {
    let middle = (u.glass.xy + u.glass.zw) * 0.5;
    return normalize(middle - p + vec2f(0.0, -0.03));
}

// Light along the edge of the desk things or chair that faces the monitor: near, and a wider wash.
fn rim(p: vec2f, channel: i32) -> f32 {
    let to = toward(p);
    let here = cover(p)[channel];
    if (here <= 0.0) {
        return 0.0;
    }
    var thin = 0.0;
    var wide = 0.0;
    for (var k = 1; k <= 8; k++) {
        thin += here - cover(p + to * 0.00083 * f32(k))[channel] * here;
        wide += here - cover(p + to * 0.0034 * f32(k))[channel] * here;
    }
    return thin / 8.0 + 0.30 * wide / 8.0;
}

// The same for the robot.
fn shine(p: vec2f, here: f32) -> f32 {
    if (here <= 0.0) {
        return 0.0;
    }
    let to = toward(p);
    var thin = 0.0;
    var wide = 0.0;
    for (var k = 1; k <= 6; k++) {
        thin += here - pieces(parts, p + to * 0.0011 * f32(k)) * here;
        wide += here - pieces(parts, p + to * 0.0045 * f32(k)) * here;
    }
    return thin / 6.0 + 0.30 * wide / 6.0;
}

// The sprites on one side of the robot.
fn swirls(p: vec2f, behind: bool) -> vec3f {
    var light = vec3f(0.0);
    for (var i = 0; i < i32(u.head.z); i++) {
        let s = sprites[i];
        if ((s.turn.y < 0.0) != behind) {
            continue;
        }
        let d = p - s.centre;
        let c = cos(s.turn.x);
        let n = sin(s.turn.x);
        let q = vec2f(c * d.x + n * d.y, c * d.y - n * d.x) / s.half;
        if (abs(q.x) >= 1.0 || abs(q.y) >= 1.0) {
            continue;
        }
        let a = textureSampleLevel(ideas, smooth_sampler, mix(s.uv0, s.uv1, q * 0.5 + 0.5), 0.0).r;
        let hot = smoothstep(0.55, 1.0, a);
        light += (s.colour.rgb * a + vec3f(0.45) * hot) * s.colour.a;
    }
    return light;
}

// A faint trail along an orbit.
fn orbit(p: vec2f, centre: vec2f, radii: vec2f, phase: f32) -> f32 {
    let q = (p - centre) / radii;
    let r = length(q);
    let d = abs(r - 1.0) * min(radii.x, radii.y);
    let along = 0.5 + 0.5 * sin(atan2(q.y, q.x) * 2.0 + phase);
    return (exp(-d * d / 0.000006) * 0.6 + exp(-d / 0.012) * 0.25) * along * along;
}

@fragment
fn fs(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let res = u.view.xy;
    let t = u.view.z;
    let sync = u.view.w;
    let flash = u.head.w;
    let uv = at.xy / res;
    // Where this pixel is in the scene.
    let p = ((at.xy - res * 0.5) / res.y - u.place.xy) / u.place.z;
    let glass = u.glass;
    let middle = (glass.xy + glass.zw) * 0.5;

    // The room, lit by what spills from the monitor. The branches outside stir.
    let w = u.window;
    // A slow bend, more at the top than the bottom.
    let high = clamp((w.w - p.y) / 0.4, 0.0, 1.0);
    let sway = 0.0011 * high * high * (sin(t * 0.8) + 0.35 * sin(t * 1.9 + 1.0)) * (1.0 + 2.0 * u.air.y);
    let middle_bar = (w.x + w.z) * 0.5;
    let pane = p.x > w.x && p.x < w.z && p.y > w.y && p.y < w.w
        && abs(p.x - middle_bar) > 0.0052 && abs(p.y + 0.17) > 0.0052;
    var col = textureSampleLevel(room, smooth_sampler, uv, 0.0).rgb;
    if (pane) {
        col = outdoors(col, p, sway, t);
    }
    // Lightning lights the room a little too.
    col += vec3f(0.10, 0.13, 0.20) * u.weather.w * exp(-outside(p, w) / 0.25) * select(1.0, 0.0, pane);
    let away = outside(p, glass);
    let spill = exp(-away / 0.13) * 0.55 + exp(-length((p - middle) * vec2f(0.8, 1.2)) / 0.45) * 0.35;
    col += GLOW * spill * 0.20 * (1.0 + sync + 2.6 * flash);
    col *= (0.93 + 0.14 * noise(p * 260.0)) * (1.0 + 0.9 * flash);

    // The floor.
    if (p.y > 0.36) {
        let near = exp(-length((p - vec2f(middle.x, 0.40)) * vec2f(1.0, 3.0)) / 0.30);
        let plank = 0.86 + 0.14 * noise(vec2f(p.x * 3.0 / (p.y - 0.2), p.y * 140.0));
        col = (vec3f(0.018, 0.017, 0.022) + GLOW * near * 0.075 * (1.0 + 2.0 * flash)) * plank;
    }

    let shape = cover(p);

    // Desk and monitor.
    var wood = vec3f(0.020, 0.022, 0.034);
    if (p.y > 0.253 && p.y < 0.318 && p.x > -0.67 && p.x < 0.75) {
        // The desk top catches the light; its front edge does not.
        let pool = exp(-length((p - vec2f(middle.x, 0.253)) * vec2f(0.8, 4.0)) / 0.22);
        wood = vec3f(0.028, 0.022, 0.026) + GLOW * pool * select(0.05, 0.34, p.y < 0.288);
        wood *= 0.85 + 0.25 * noise(vec2f(p.x * 14.0, p.y * 420.0));
    }
    // Rows of keys.
    if (p.y > 0.243 && p.y < 0.259 && p.x > -0.245 && p.x < 0.285) {
        let key = fract(vec2f(p.x * 80.0 + floor(p.y * 190.0) * 0.4, p.y * 190.0));
        wood += GLOW * 0.16 * step(0.18, key.x) * step(0.30, key.y);
    }
    col = mix(col, wood + GLOW * rim(p, 0) * 0.42 * (1.0 + 1.5 * flash), shape.x);
    // A small light on the tower.
    col += vec3f(0.2, 1.0, 0.6) * exp(-length(p - vec2f(0.49, 0.385)) / 0.0035);

    // The screen itself.
    let on = (p - glass.xy) / (glass.zw - glass.xy);
    if (all(on >= vec2f(0.0)) && all(on <= vec2f(1.0))) {
        let lit = textureSampleLevel(screen, smooth_sampler, on, 0.0).rgb;
        let edge = 1.0 - 0.25 * pow(length(on - 0.5) * 1.35, 3.0);
        col = lit * (1.18 + 0.45 * sync + 0.9 * flash) * edge + vec3f(0.008, 0.016, 0.030) + GLOW * 0.35 * flash;
    } else {
        col += GLOW * exp(-away / 0.022) * 0.16;
    }

    // Steam from the mug.
    let rise = (u.mug.y - 0.038 - p.y) / 0.13;
    if (rise > 0.0 && rise < 1.0) {
        for (var k = 0; k < 2; k++) {
            let x = u.mug.x - 0.011 + 0.022 * f32(k) + 0.014 * rise * sin(rise * 9.0 + f32(k) * 0.7 - t);
            let d = abs(p.x - x);
            col += vec3f(0.10, 0.14, 0.20) * exp(-d * d / (0.000010 + 0.00008 * rise * rise)) * sin(rise * 3.14) * 0.7 * u.mug.w;
        }
    }

    let painted = pieces(parts, p);
    let lit = toward(p) * 0.003;
    let cup = mug(p);
    let lower = forearm(p);
    let upper = upper_arm(p);
    let robot = max(painted, max(solid(upper), solid(lower)));
    col += swirls(p, true) * (1.0 - max(robot, solid(cup)));

    if (cup < 0.03) {
        let china = vec3f(0.034, 0.024, 0.030) + GLOW * edge(cup, mug(p + lit)) * 0.75 * (1.0 + 1.5 * flash);
        col = mix(col, china, solid(cup));
    }
    let metal = vec3f(0.022, 0.028, 0.045);
    if (lower < 0.03) {
        let bright = GLOW * edge(lower, forearm(p + lit)) * (0.95 + 0.8 * sync + 1.6 * flash);
        col = mix(col, metal + bright, solid(lower));
    }

    // The robot, dark metal against the screen, and the chair in front of it.
    let weave = 0.75 + 0.5 * noise(p * 340.0);
    let head = u.head.xy;
    if (painted > 0.0) {
        let seam = seams(p);
        // The lower lip of each seam catches the light.
        let lip = seams(p - vec2f(0.0, 0.0024));
        let brushed = noise(p * vec2f(45.0, 620.0));
        let sheen = exp(-pow((p.x - head.x + (p.y - head.y) * 0.45 + 0.055) / 0.040, 2.0))
            + 0.5 * exp(-pow((p.x - head.x - (p.y - head.y) * 0.30 - 0.110) / 0.022, 2.0));
        var body = vec3f(0.020, 0.025, 0.040) * (0.85 + 0.3 * brushed);
        body += GLOW * sheen * (0.050 + 0.030 * brushed) * (1.0 + 2.0 * flash);
        body += GLOW * shine(p, painted) * (1.20 + 0.8 * sync + 1.6 * flash);
        body *= 1.0 - 0.75 * seam;
        body += GLOW * max(lip - seam, 0.0) * 0.20;
        col = mix(col, body, painted);
    }
    if (upper < 0.03) {
        let bright = GLOW * edge(upper, upper_arm(p + lit)) * (0.95 + 0.8 * sync + 1.6 * flash);
        col = mix(col, metal + bright, solid(upper));
    }
    // Its lights: antenna, ears and a charge meter on the back.
    let mood = mix(vec3f(1.0, 0.62, 0.22), vec3f(0.30, 0.95, 1.0), sync) * (1.0 + 1.2 * flash);
    let h = on_head(p);
    let tip = length(h - head - vec2f(0.0, -0.122));
    col += mood * (smoothstep(0.0085, 0.0050, tip) + 0.35 * exp(-tip / (0.014 + 0.03 * flash)));
    for (var k = 0; k < 2; k++) {
        let ear = length(h - head - vec2f(f32(k * 2 - 1) * 0.079, -0.003));
        col += mood * (smoothstep(0.0075, 0.0055, ear) * 0.85 + 0.12 * exp(-ear / 0.012));
    }
    for (var k = 0; k < 5; k++) {
        let d = abs(p - head - vec2f(0.017 * f32(k - 2), 0.178)) - vec2f(0.0050, 0.0095);
        let led = length(max(d, vec2f(0.0)));
        let on = select(0.12, 1.0, f32(k) < 5.0 * u.limbs.w);
        col += mood * (smoothstep(0.0016, 0.0, led) * 0.8 + 0.07 * exp(-led / 0.007)) * on;
    }
    let seat = vec3f(0.017, 0.016, 0.024) * weave + GLOW * rim(p, 1) * 0.42 * (1.0 + 1.5 * flash);
    col = mix(col, seat, shape.y);

    // Thoughts and their echo.
    col += vec3f(1.0, 0.62, 0.25) * orbit(p, head + vec2f(0.0, -0.015), vec2f(0.245, 0.092), t) * 0.34
        * u.rings.x * (1.0 - robot * step(p.y, head.y));
    col += vec3f(0.30, 0.85, 1.0) * orbit(p, middle + vec2f(0.0, -0.01), vec2f(0.55, 0.215), 2.0 - t) * 0.24
        * u.rings.y * (1.0 - robot);
    col += swirls(p, false);

    // The two reaching for one another, from the tip of the antenna.
    if (sync > 0.0) {
        let start = head + vec2f(0.0, -0.128);
        let to = vec2f(middle.x + 0.03, glass.y + 0.10);
        let along = clamp((p.y - start.y) / (to.y - start.y), 0.0, 1.0);
        for (var k = 0; k < 3; k++) {
            let fk = f32(k);
            let x = mix(start.x, to.x, along)
                + sin(along * 3.14) * (0.030 * sin(along * 11.0 + fk * 2.1 - t * 9.0));
            let d = length(vec2f(p.x - x, p.y - mix(start.y, to.y, along)));
            col += mix(vec3f(1.0, 0.7, 0.3), vec3f(0.3, 0.85, 1.0), along)
                * (exp(-d * d / 0.000004) * 0.55 + exp(-d / 0.014) * 0.12) * (sync + flash);
        }
    }
    // A ring of light goes out as they meet.
    if (flash > 0.01) {
        let r = length(p - vec2f(middle.x, middle.y + 0.05)) - (1.0 - flash) * 0.9;
        col += vec3f(0.45, 0.75, 1.0) * exp(-r * r / 0.0012) * flash * 0.35;
    }

    // Darker towards the corners, and a little grain against banding.
    let q = uv - 0.5;
    col *= 1.0 - 0.55 * pow(length(q) * 1.30, 3.0);
    col += (hash(at.xy) - 0.5) / 255.0;
    return vec4f(col * u.place.w, 1.0);
}
