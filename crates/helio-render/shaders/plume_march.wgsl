// Marches the burning exhaust along each ray at full size, over what is behind it.
//!include frame
//!include fullscreen
//!include noise

@group(1) @binding(0) var scene_depth: texture_depth_2d;
@group(1) @binding(1) var jet_table: texture_3d<f32>;
//!include plume

const JET_STEPS: u32 = 48u;
const TURNED_STEPS: u32 = 48u;

// Where a ray is inside a box: entry and exit distance.
fn box_span(o: vec3f, d: vec3f, low: vec3f, high: vec3f) -> vec2f {
    let inv = 1.0 / select(d, vec3f(1e-6), abs(d) < vec3f(1e-6));
    let a = (low - o) * inv;
    let b = (high - o) * inv;
    let near = min(a, b);
    let far = max(a, b);
    return vec2f(max(max(near.x, near.y), max(near.z, 0.0)), min(far.x, min(far.y, far.z)));
}

struct March { light: vec3f, through: f32 }

fn march(o: vec3f, d: vec3f, span: vec2f, steps: u32, dither: f32, turned: bool) -> March {
    var out = March(vec3f(0.0), 1.0);
    if span.y <= span.x { return out; }
    let h = (span.y - span.x) / f32(steps);
    for (var i = 0u; i < steps; i++) {
        let p = o + d * (span.x + (f32(i) + dither) * h);
        var f: Fire;
        if turned { f = turned_exhaust(p); } else { f = free_jet(p); }
        let pass_ = exp(-f.extinction * h);
        out.light += out.through * f.glow * h;
        out.through *= pass_;
    }
    return out;
}

@fragment
fn plume_fs(in: Fullscreen) -> @location(0) vec4f {
    if frame.engine_level <= 0.0 { discard; }
    let d = view_ray(in.uv);
    let o = frame.camera;
    let depth = textureLoad(scene_depth, vec2u(in.position.xy), 0);
    var end = 1e5;
    if depth > 0.0 { end = distance(world_from_depth(in.uv, depth), o); }
    let noise = pixel_noise(vec2u(in.position.xy));
    let reach = jet_table_radius(jet_length());
    let jet_low = vec3f(frame.nozzle.x - reach, frame.impact.y, frame.nozzle.z - reach);
    let jet_high = vec3f(frame.nozzle.x + reach, frame.nozzle.y + 0.4, frame.nozzle.z + reach);
    var jet = box_span(o, d, jet_low, jet_high);
    var turned = box_span(o, d, vec3f(frame.impact.x - 0.6, -0.2, -2.3), vec3f(frame.bucket_exit.x + 17.0, frame.impact.y + 2.6, 2.3));
    jet.y = min(jet.y, end);
    turned.y = min(turned.y, end);
    let a = march(o, d, jet, JET_STEPS, noise.x, false);
    let b = march(o, d, turned, TURNED_STEPS, noise.y, true);
    let light = a.light * b.through + b.light;
    let through = a.through * b.through;
    if light.x <= 0.0 { discard; }
    return vec4f(light * frame.exposure, 1.0 - through);
}
