// From light to screen, once: glare, the eye's night vision, a curve like film's.
//!include frame
//!include fullscreen
//!include noise

@group(1) @binding(0) var hdr: texture_2d<f32>;
@group(1) @binding(1) var veil: texture_2d<f32>;
@group(1) @binding(2) var scene_depth: texture_depth_2d;

// Mirrors the constant of the same name in src/lib.rs.
const HEADROOM: f32 = 8.0;

// Share of light the eye scatters into the veil (docs/direction, night engine firing, 4.8).
const VEIL: f32 = 0.10;

// Weights of the gray that bright color fades toward.
const PALE: vec3f = vec3f(0.25, 0.40, 0.35);

// Our own film: an S-shaped curve on the logarithm of light, after a fifth of the color is taken out and before it
// is put back. So a hot source goes white in the middle and keeps its color at the edge. Tuned by judgment.
fn film(color: vec3f) -> vec3f {
    let x = pow(max(mix(color, vec3f(dot(color, PALE)), 0.2), vec3f(0.0)), vec3f(0.757));
    var c = clamp(1.067 * pow(x / (x + 0.404), vec3f(1.155)) - 0.0128, vec3f(0.0), vec3f(1.0));
    c = mix(vec3f(luminance(c)), c, 1.4);
    c = mix(vec3f(dot(c, PALE)), c, 1.25);
    return pow(max(c, vec3f(0.0)), vec3f(2.2));
}

// Eyes and film used to lamplight take it for nearly white: 3,400 K drawn as the screen's white (Bradford).
const LAMPLIGHT = mat3x3f(0.8228, 0.0150, 0.0299, -0.3184, 1.1099, 0.1095, -0.0635, -0.0245, 2.2609);

// In very dim light the eye sees no color and is more sensitive to blue. `real` is the brightness before the eye
// adapted, cd/m². Film keeps its color.
fn night_vision(c: vec3f, real: f32) -> vec3f {
    let day = select(1.0, smoothstep(-3.5, -1.0, log2(max(real, 1e-7)) / 3.3219), frame.local_eye > 0.0);
    let rod = dot(c, vec3f(0.08, 0.60, 0.42));
    return mix(rod * vec3f(0.82, 1.0, 1.06), max(LAMPLIGHT * c, vec3f(0.0)), day);
}

// Each part of the retina adapts to the light that falls near it, so the eye reads a flame and the steel beside
// it at once, where a camera must choose. `around` is the light of the wider neighborhood.
fn locally_adapted(c: vec3f, around: vec3f) -> vec3f {
    if frame.local_eye <= 0.0 { return c; }
    let own = log2(luminance(c) / 0.18 + 1e-4);
    let near = log2(luminance(around) / 0.18 + 1e-4);
    let stops = mix(near, own, 0.5);
    // It closes against glare far more than it opens for the dark.
    return c * exp2(-frame.local_eye * select(0.25 * stops, stops, stops > 0.0));
}

// Largest bend, radians. Hot air seen from the side bends light by a few ten-thousandths (direction sheet, ART-12).
const LARGEST_BEND: f32 = 0.0006;

// How far the hot air between the camera and what lies behind it moves the picture.
fn shimmer(uv: vec2f) -> vec2f {
    let heat = clamp(frame.engine_level * 3.0, 0.0, 1.0);
    if heat + frame.lazy <= 0.0 { return vec2f(0.0); }
    let d = view_ray(uv);
    let o = frame.camera;
    // Where the line of sight passes the exhaust: through the plane of the trench, or closest to its axis.
    var t = -o.z / select(d.z, 1e-5, abs(d.z) < 1e-5);
    if t <= 0.0 { t = dot(frame.bucket_exit - o, d); }
    if t <= 0.0 { return vec2f(0.0); }
    let depth = textureLoad(scene_depth, vec2u(uv * frame.size), 0);
    // Bent light moves what is far behind the gas and hardly anything right behind it.
    var reach = 1.0;
    if depth > 0.0 { reach = 1.0 - t / distance(world_from_depth(uv, depth), o); }
    if reach <= 0.0 { return vec2f(0.0); }
    let p = o + d * t;
    let above = max(p.y - 1.0, 0.0);
    let along = smoothstep(-2.0, 2.0, p.x) * exp(-max(p.x - 6.0, 0.0) * 0.07);
    let over_trench = along * exp(-above * 0.28);
    // The leftover flame's own hot gas rises past the nozzle.
    let beside = p.x - frame.nozzle.x;
    let over_flame = frame.lazy * exp(-beside * beside * 1.2) * smoothstep(-1.5, 0.5, p.y - frame.nozzle.y) * exp(-max(p.y - frame.nozzle.y, 0.0) * 0.35);
    let amount = max(heat * over_trench, over_flame);
    if amount < 0.01 { return vec2f(0.0); }
    let q = vec2f(p.x * 2.2 - frame.time * 1.5, p.y * 1.5 - frame.time * 5.0);
    var bend = vec2f(noise2(q, 3u) + 0.5 * noise2(q * 2.7, 4u), noise2(q + 9.0, 5u) + 0.5 * noise2(q * 2.7 + 9.0, 6u)) / 0.75 - 1.0;
    bend /= max(length(bend), 1.0);
    return bend * (reach * amount * LARGEST_BEND / frame.pixel_angle) / frame.size;
}

fn sharpened(uv: vec2f) -> vec3f {
    let t = 1.0 / vec2f(textureDimensions(hdr));
    let c = textureSampleLevel(hdr, linear_clamp, uv, 0.0).rgb;
    let a = textureSampleLevel(hdr, linear_clamp, uv + vec2f(t.x, 0.0), 0.0).rgb;
    let b = textureSampleLevel(hdr, linear_clamp, uv - vec2f(t.x, 0.0), 0.0).rgb;
    let d = textureSampleLevel(hdr, linear_clamp, uv + vec2f(0.0, t.y), 0.0).rgb;
    let e = textureSampleLevel(hdr, linear_clamp, uv - vec2f(0.0, t.y), 0.0).rgb;
    let low = min(c, min(min(a, b), min(d, e)));
    let high = max(c, max(max(a, b), max(d, e)));
    return clamp(c + (c - 0.25 * (a + b + d + e)) * 0.35, low, high);
}

// Half a step of the screen's own code, which the target encodes to, so that slow gradients don't band. In
// light itself it would be grain in every dark part.
fn dithered(light: vec3f, noise: f32) -> vec3f {
    let code = select(1.055 * pow(light, vec3f(1.0 / 2.4)) - 0.055, light * 12.92, light < vec3f(0.0031308));
    let moved = max(code + (noise - 0.5) / 255.0, vec3f(0.0));
    return select(pow((moved + 0.055) / 1.055, vec3f(2.4)), moved / 12.92, moved < vec3f(0.04045));
}

@fragment
fn output_fs(in: Fullscreen) -> @location(0) vec4f {
    let around = HEADROOM * textureSampleLevel(veil, linear_clamp, in.uv, 0.0).rgb;
    let seen = mix(HEADROOM * sharpened(in.uv + shimmer(in.uv)), around, VEIL);
    let real = luminance(seen) / (HEADROOM * frame.exposure);
    let light = film(night_vision(locally_adapted(seen, around), real));
    return vec4f(dithered(light, pixel_noise(vec2u(in.position.xy)).x), 1.0);
}
