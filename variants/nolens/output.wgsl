// From light to screen, once: glare, the eye's night vision, a curve like film's.
//!include frame
//!include fullscreen
//!include noise
//!include tone

@group(1) @binding(0) var hdr: texture_2d<f32>;
@group(1) @binding(1) var veil: texture_2d<f32>;
@group(1) @binding(2) var scene_depth: texture_depth_2d;
@group(1) @binding(3) var allowed: texture_2d<f32>;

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

// The same bend as an image, in radians to the right and down, for a check.
@fragment
fn bend_fs(in: Fullscreen) -> @location(0) vec4f {
    return vec4f(shimmer(in.uv) * frame.size * frame.pixel_angle, 0.0, 0.0);
}

// Share of its light that this place keeps. The strictest limit close by holds, or a bright place would leak past
// the edge of its cell.
fn kept(uv: vec2f) -> f32 {
    if frame.calmed == 0.0 { return 1.0; }
    let t = 1.0 / vec2f(textureDimensions(allowed));
    var share = textureSampleLevel(allowed, linear_clamp, uv, 0.0).z;
    for (var i = 0; i < 4; i++) {
        let s = select(-1.0, 1.0, (i & 1) == 1);
        share = min(share, textureSampleLevel(allowed, linear_clamp, uv + t * select(vec2f(s, 0.0), vec2f(0.0, s), i >= 2), 0.0).z);
    }
    return share;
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

// The screen's own code, up or down by chance, so that slow gradients don't band. In light itself it would be grain
// in every dark part. It is rounded here and not by the target, because drivers may round a tenth of a step off: on
// Metal and Direct3D that lit one in ten pixels of a black picture.
fn dithered(light: vec3f, noise: f32) -> vec3f {
    let exact = select(1.055 * pow(light, vec3f(1.0 / 2.4)) - 0.055, light * 12.92, light < vec3f(0.0031308));
    let code = min(floor(exact * 255.0 + noise), vec3f(255.0)) / 255.0;
    return select(pow((code + 0.055) / 1.055, vec3f(2.4)), code / 12.92, code < vec3f(0.04045));
}

@fragment
fn output_fs(in: Fullscreen) -> @location(0) vec4f {
    if frame.size.x > 0.0 { return vec4f(textureSampleLevel(hdr, linear_clamp, in.uv, 0.0).rgb, 1.0); }
    let around = HEADROOM * textureSampleLevel(veil, linear_clamp, in.uv, 0.0).rgb;
    let light = on_screen(HEADROOM * sharpened(in.uv + shimmer(in.uv)), around, 1.0) * kept(in.uv);
    return vec4f(dithered(light, pixel_noise(vec2u(in.position.xy)).x), 1.0);
}
