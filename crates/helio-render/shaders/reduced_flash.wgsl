// For people whom sudden light harms (game design, 8.7): brightness on the screen rises slowly and never
// passes what it will be once the eye has settled. A coarse grid over the picture remembers how bright each cell was allowed to be. It limits the screen, not
// the light: exposure, shadows and instruments stay the same.
//!include frame
//!include fullscreen
//!include tone

@group(1) @binding(0) var picture: texture_2d<f32>;    // at a quarter of its size
@group(1) @binding(1) var veil: texture_2d<f32>;
@group(1) @binding(2) var before: texture_2d<f32>;

// Fastest change that this pass makes, in display white per second. Tuned by judgment: the ignition takes over a second.
const PACE: f32 = 0.35;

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

// What was allowed, and the share of its light that the picture keeps.
@fragment
fn limit_fs(in: Fullscreen) -> @location(0) vec4f {
    let cell = look(in.uv);
    // A cut to another camera is a new picture, not a flash.
    if frame.prev_exposure <= 0.0 { return vec4f(cell.now, 1.0, 1.0); }
    let was = frame.prev_view_proj * vec4f(view_ray(in.uv), 0.0);
    let uv = vec2f(was.x, -was.y) / max(was.w, 1e-6) * 0.5 + 0.5;
    let last = textureSampleLevel(before, linear_clamp, uv, 0.0).xy;
    // Light that the last frames still average makes the settled picture look too dark at first, so that is
    // approached at the same pace.
    let allowed = min(cell.now, clamp(cell.settled, last - PACE * frame.dt, last + PACE * frame.dt));
    let share = allowed / max(cell.now, vec2f(1e-4));
    return vec4f(allowed, pow(min(share.x, share.y), 2.2), 1.0);
}

// Lets everything through, and is ready for the choice to change.
@fragment
fn free_fs(in: Fullscreen) -> @location(0) vec4f { return vec4f(look(in.uv).now, 1.0, 1.0); }
