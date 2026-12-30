// Marches the burning exhaust along each ray at full size, and lays it over the solid scene together with the steam
// behind it and before it. The blend state multiplies what is there by alpha.
//!include frame
//!include fullscreen
//!include noise

@group(1) @binding(0) var scene_depth: texture_depth_2d;
@group(1) @binding(1) var jet_table: texture_3d<f32>;
//!include plume
//!include steam_composite

const JET_STEP: f32 = 0.06;      // m
const MOST_JET_STEPS: f32 = 36.0;
const STRIKE_STEPS: u32 = 40u;

// Where a ray is inside a box: entry and exit distance.
fn box_span(o: vec3f, d: vec3f, low: vec3f, high: vec3f) -> vec2f {
    let inv = 1.0 / select(d, vec3f(1e-6), abs(d) < vec3f(1e-6));
    let a = (low - o) * inv;
    let b = (high - o) * inv;
    let near = min(a, b);
    let far = max(a, b);
    return vec2f(max(max(near.x, near.y), max(near.z, 0.0)), min(far.x, min(far.y, far.z)));
}

// The part of `span` within the jet, which is much narrower than its box beside the nozzle.
fn within_jet(o: vec3f, d: vec3f, span: vec2f) -> vec2f {
    if span.y <= span.x { return span; }
    let level = max(dot(d.xz, d.xz), 1e-6);
    let from_axis = o.xz - frame.nozzle.xz;
    let middle = -dot(from_axis, d.xz) / level;
    let gap = from_axis + d.xz * middle;
    let lowest = o.y + min(d.y * span.x, d.y * span.y);
    let reach = jet_table_radius(max(frame.nozzle.y - lowest, 0.0));
    let half = sqrt(max(reach * reach - dot(gap, gap), 0.0) / level);
    return vec2f(max(span.x, middle - half), min(span.y, middle + half));
}

// What a march looks for: 0 the jet, 1 the patch where it strikes, 2 leftover flame.
struct March { light: vec3f, through: f32 }

fn march(o: vec3f, d: vec3f, span: vec2f, steps: u32, dither: f32, kind: u32) -> March {
    var out = March(vec3f(0.0), 1.0);
    if span.y <= span.x { return out; }
    let h = (span.y - span.x) / f32(steps);
    for (var i = 0u; i < steps; i++) {
        let p = o + d * (span.x + (f32(i) + dither) * h);
        var f: Fire;
        switch kind {
            case 0u: { f = free_jet(p); }
            case 1u: { f = strike(p); }
            default: { f = lazy_flame(p); }
        }
        let pass_ = exp(-f.extinction * h);
        out.light += out.through * f.glow * h;
        out.through *= pass_;
    }
    return out;
}

// The fire along the ray from `o` along `d`, up to `end`.
fn fire(o: vec3f, d: vec3f, end: f32, pixel: vec2u) -> March {
    if frame.engine_level + frame.lazy + frame.igniter <= 0.0 { return March(vec3f(0.0), 1.0); }
    let noise = pixel_noise(pixel);
    let reach = jet_table_radius(jet_length());
    let jet_low = vec3f(frame.nozzle.x - reach, frame.impact.y - PLATE_FALLS, frame.nozzle.z - reach);
    let jet_high = vec3f(frame.nozzle.x + reach, frame.nozzle.y + 0.4, frame.nozzle.z + reach);
    var jet = box_span(o, d, jet_low, jet_high);
    var patch_ = box_span(o, d, frame.impact - vec3f(0.4, 0.75, 0.5), frame.impact + vec3f(0.8, 0.5, 0.5));
    jet.y = min(jet.y, end);
    patch_.y = min(patch_.y, end);
    jet = within_jet(o, d, jet);
    let a = march(o, d, jet, u32(clamp((jet.y - jet.x) / JET_STEP, 8.0, MOST_JET_STEPS)), noise.x, 0u);
    let b = march(o, d, patch_, STRIKE_STEPS, noise.y, 1u);
    var leftover = March(vec3f(0.0), 1.0);
    if frame.lazy > 0.0 {
        var tongues = box_span(o, d, frame.nozzle - vec3f(1.0, 2.42, 1.0), frame.nozzle + vec3f(1.0, 0.8, 1.0));
        tongues.y = min(tongues.y, end);
        leftover = march(o, d, tongues, 40u, noise.z, 2u);
    }
    let light = (a.light * b.through + b.light) * leftover.through + leftover.light + sparks(o, d, end);
    let clear = through_air(distance(o, frame.nozzle));
    return March(within_range(light * (clear * frame.exposure)), a.through * b.through * leftover.through);
}

const SKY: f32 = 20000.0;

@fragment
fn fire_and_steam_fs(in: Fullscreen) -> @location(0) vec4f {
    let pixel = vec2u(in.position.xy);
    let depth = textureLoad(scene_depth, pixel, 0);
    var far = SKY;
    if depth > 0.0 { far = min(distance(world_from_depth(in.uv, depth), frame.camera), SKY); }
    let steam = steam_around(in.uv, far);
    let fire = fire(frame.camera, view_ray(in.uv), far, pixel);
    let behind = fire.light + fire.through * steam.back.rgb;
    return vec4f(within_range(steam.front.rgb + steam.front.a * behind), steam.front.a * fire.through * steam.back.a);
}
