// For people whom sudden light harms (game design, 8.7): brightness on the screen rises slowly, still more slowly
// after a fall, and never passes what it will be once the eye has settled. So a fire that flickers keeps the
// brightness of its darker moments. A coarse grid over the picture remembers what each cell was allowed. It limits
// the screen, not the light: exposure, shadows and instruments stay the same.
//!include frame
//!include fullscreen
//!include tone

@group(1) @binding(0) var picture: texture_2d<f32>;    // at a quarter of its size
@group(1) @binding(1) var veil: texture_2d<f32>;
@group(1) @binding(2) var before: texture_2d<f32>;

// Fastest change that this pass makes, in display white per second. Tuned by judgment: the ignition takes over a second.
const PACE: f32 = 0.35;
// The pace after a fall of HOLD or more, until that fall is forgotten. However far a cell fell, that takes a second or
// two. A swing of 5% then comes back once a second at most (ART-10).
const PACE_AFTER_FALL: f32 = 0.04;
const HOLD: f32 = 0.025;
const FORGET: f32 = 1.0;

// Average and highest value on the screen in one cell, as a share of its white: now, and when the eye has settled.
struct Cell { now: vec2f, settled: vec2f }

fn value(light: vec3f) -> f32 { return pow(luminance(light), 1.0 / 2.2); }

fn look(uv: vec2f) -> Cell {
    let size = 1.0 / vec2f(textureDimensions(before));
    var cell = Cell(vec2f(0.0), vec2f(0.0));
    for (var i = 0u; i < 16u; i++) {
        let at = uv + (vec2f(vec2u(i % 4u, i / 4u)) * 0.25 - 0.375) * size;
        let light = HEADROOM * textureSampleLevel(picture, linear_clamp, at, 0.0).rgb;
        let around = HEADROOM * textureSampleLevel(veil, linear_clamp, at, 0.0).rgb;
        let now = value(on_screen(light, around, 1.0));
        let settled = value(on_screen(light, around, frame.still_to_close));
        cell.now = vec2f(cell.now.x + now / 16.0, max(cell.now.y, now));
        cell.settled = vec2f(cell.settled.x + settled / 16.0, max(cell.settled.y, settled));
    }
    return cell;
}

// What was allowed, the share of its light that the picture keeps, and how far the cell fell of late.
@fragment
fn limit_fs(in: Fullscreen) -> @location(0) vec4f {
    let cell = look(in.uv);
    // A cut to another camera is a new picture, not a flash.
    if frame.prev_exposure <= 0.0 { return vec4f(cell.now, 1.0, 0.0); }
    let was = frame.prev_view_proj * vec4f(view_ray(in.uv), 0.0);
    let uv = vec2f(was.x, -was.y) / max(was.w, 1e-6) * 0.5 + 0.5;
    let memory = textureSampleLevel(before, linear_clamp, uv, 0.0);
    let last = memory.xy;
    let fallen = memory.w * exp(-frame.dt / FORGET);
    let pace = mix(PACE, PACE_AFTER_FALL, saturate(fallen / HOLD));
    // Light that the last frames still average makes the settled picture look too dark at first, so that is
    // approached at the same pace.
    let allowed = min(cell.now, clamp(cell.settled, last - PACE * frame.dt, last + pace * frame.dt));
    let share = allowed / max(cell.now, vec2f(1e-4));
    return vec4f(allowed, pow(min(share.x, share.y), 2.2), min(fallen + max(last.x - allowed.x, 0.0), 2.0 * HOLD));
}

// Lets everything through, and is ready for the choice to change.
@fragment
fn free_fs(in: Fullscreen) -> @location(0) vec4f { return vec4f(look(in.uv).now, 1.0, 0.0); }
