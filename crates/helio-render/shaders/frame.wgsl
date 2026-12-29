// Group 0, shared by every pass. Mirrors `FrameUniform` in src/frame.rs.
// Lengths are meters, light is photometric and linear Rec. 709: candela for sources,
// candela per square meter for what the camera sees. `exposure` turns that into what images store
// and is applied before anything is written to a 16-bit float target.

const PI: f32 = 3.14159265359;
const MAX_EMITTERS: u32 = 10u;
const MAX_LAMPS: u32 = 8u;
const GLOW_STEPS: f32 = 17.0;    // the solids' image holds a glow of up to 2^17 cd/m², by its logarithm

// A piece of burning exhaust that lights the scene.
struct Emitter {
    position: vec3f,
    radius: f32,
    intensity: vec3f,   // candela, the same in all directions
    shadow: f32,        // first of its six shadow layers
}

struct Lamp {
    position: vec3f,
    cos_outer: f32,
    direction: vec3f,
    cos_inner: f32,
    intensity: vec3f,   // candela on the beam's axis
    shadow: f32,
    view_proj: mat4x4f,
}

struct Frame {
    view_proj: mat4x4f,          // jittered
    inv_view_proj: mat4x4f,      // jittered
    prev_view_proj: mat4x4f,     // of the last frame, not jittered
    view_proj_steady: mat4x4f,   // not jittered
    camera: vec3f,
    time: f32,                   // seconds since the scene's epoch
    size: vec2f,                 // of the full-resolution picture
    jitter: vec2f,               // in clip space
    exposure: f32,
    prev_exposure: f32,
    index: u32,                  // frame counter, for noise
    dt: f32,
    emitter_count: u32,
    lamp_count: u32,
    engine_level: f32,           // how hard the jet blows, the mean over this picture's time: `jet_strength` in src/lib.rs
    igniter: f32,
    sky_light: vec3f,            // illuminance from the night sky, lux
    haze: f32,                   // scattering of the clear night air, 1/m
    wind: vec3f,
    mirror: f32,                 // 1 while drawing the reflected view
    nozzle: vec3f,               // center of the nozzle exit
    nozzle_radius: f32,
    impact: vec3f,               // where the jet meets the deflector
    lazy: f32,                   // leftover alcohol burning after the last flow, over the most there is
    bucket_exit: vec3f,          // center of the opening the turned exhaust leaves through
    pixel_angle: f32,            // angle one pixel covers, radians
    floodlights: f32,            // the stand's own lamps, 0 to 1
    night: f32,                  // the sky's light, 1, or 0 for a check in the dark
    fire_dial: f32,              // light of the fire over what the simulation expects
    local_eye: f32,              // how far each part of the eye adapts by itself, 0 for a camera
    still_to_close: f32,         // exposure where the eye is heading over the one it has now, 1 at most
    kindled: f32,                // light of the fire and the lamps over what it was in the last picture
    parts_ahead: f32,            // share of the light that the eye's parts already adapt to, 1 with reduced flash on
    stirred: f32,                // how far the light has changed of late, in stops
    ray_corner: vec2f,           // where in its block of pixels a ray through the steam passes, from the block's middle,
    ray_corner_before: vec2f,    // and where in the last picture
    ray_first: vec2u,            // the first ray that is followed this time,
    ray_step: u32,               // and how far it is to the next: 1, or 2 if the other three come from earlier pictures
    ray_turn: u32,               // how often this ray has been followed, for noise
    lip_glow: vec4f,             // color of the glow of the nozzle's hot lip, and its strength in cd/m²
    emitters: array<Emitter, 10>,
    lamps: array<Lamp, 8>,
}

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var linear_clamp: sampler;
@group(0) @binding(2) var linear_repeat: sampler;
@group(0) @binding(3) var nearest_clamp: sampler;
@group(0) @binding(4) var blue_noise: texture_2d<f32>;

// Where the ray through this pixel meets reversed depth `d`.
fn world_from_depth(uv: vec2f, d: f32) -> vec3f {
    let p = frame.inv_view_proj * vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, d, 1.0);
    return p.xyz / p.w;
}

// Depth 0 lies at infinity, where the camera's own place drops out. Taking the difference to a point close by
// instead would lose whole pixels to rounding a kilometer from the origin.
fn view_ray(uv: vec2f) -> vec3f {
    return normalize((frame.inv_view_proj * vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0)).xyz);
}

// Where in its block of pixels a ray drawn at half size passes, in units of the block from its middle.
// It takes turns, so that every pixel is seen.
fn corner_of_block() -> vec2f { return frame.ray_corner; }

// Share of light that clear air lets through over this many meters (PRP-M22).
fn through_air(distance: f32) -> f32 { return exp(-frame.haze * distance); }

// Four independent values in 0..1 per pixel, different each frame.
fn pixel_noise(pixel: vec2u) -> vec4f { return noise_at(pixel, frame.index); }

// The same for a ray through the steam, different each time it is followed.
fn ray_noise(ray: vec2u) -> vec4f { return noise_at(ray, frame.ray_turn); }

fn noise_at(pixel: vec2u, turn: u32) -> vec4f {
    let n = textureLoad(blue_noise, pixel % vec2u(128u), 0);
    let k = f32(turn % 64u);
    return fract(n + k * vec4f(0.754877666, 0.569840291, 0.618033989, 0.819172513));
}

fn luminance(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }

// Dims light an image could not hold, all colors alike. Two such layers still add up to less than a half-size float ends at.
fn within_range(c: vec3f) -> vec3f { return c * min(1.0, 3e4 / max(max(c.r, max(c.g, c.b)), 1.0)); }
