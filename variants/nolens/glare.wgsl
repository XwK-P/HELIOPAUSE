// The veil of light an eye or a lens scatters around everything it sees, in proportion to its brightness.
// Halved again and again, then added back up. No threshold, and no light is made or lost.
//!include frame
//!include fullscreen

@group(1) @binding(0) var source: texture_2d<f32>;

fn at(uv: vec2f) -> vec3f { return textureSampleLevel(source, linear_clamp, uv, 0.0).rgb; }

fn halved(uv: vec2f) -> vec3f {
    let t = 1.0 / vec2f(textureDimensions(source));
    var c = at(uv) * 0.125;
    c += (at(uv + t * vec2f(-2.0, -2.0)) + at(uv + t * vec2f(2.0, -2.0)) + at(uv + t * vec2f(-2.0, 2.0)) + at(uv + t * vec2f(2.0, 2.0))) * 0.03125;
    c += (at(uv + t * vec2f(0.0, -2.0)) + at(uv + t * vec2f(-2.0, 0.0)) + at(uv + t * vec2f(2.0, 0.0)) + at(uv + t * vec2f(0.0, 2.0))) * 0.0625;
    c += (at(uv + t * vec2f(-1.0, -1.0)) + at(uv + t * vec2f(1.0, -1.0)) + at(uv + t * vec2f(-1.0, 1.0)) + at(uv + t * vec2f(1.0, 1.0))) * 0.125;
    return c;
}

@fragment
fn glare_down_fs(in: Fullscreen) -> @location(0) vec4f { return vec4f(halved(in.uv), 1.0); }

// How far the fire has moved across the picture since the last frame, as a share of the picture's size.
fn fire_moved() -> vec2f {
    let now = frame.view_proj_steady * vec4f(frame.impact, 1.0);
    let was = frame.prev_view_proj * vec4f(frame.impact, 1.0);
    if min(now.w, was.w) <= 0.0 { return vec2f(1.0); }
    return 0.5 * (now.xy / now.w - was.xy / was.w);
}

// Blended over what is there, so that a speck that falls between pixels in one frame doesn't make the veil flicker.
// What is there was stored at the last frame's exposure. It counts for nothing after a cut, and for less where the
// camera moves on, or the old veil would hang behind.
@fragment
fn glare_settle_fs(in: Fullscreen) -> @location(0) vec4f {
    let cells = 0.5 * vec2f(textureDimensions(source));
    let kept = select(0.0, 0.8 * exp(-length(fire_moved() * cells)), frame.prev_exposure > 0.0);
    let scale = min(frame.exposure / max(frame.prev_exposure, 1e-12), 1.25);
    return vec4f(halved(in.uv) * (1.0 - kept), 1.0 - kept * scale);
}

@group(1) @binding(1) var wider: texture_2d<f32>;

// Adds the wider veil to this one. `GLARE_WIDE` is the share handed on to wider scales.
const GLARE_WIDE: f32 = 0.62;

fn tent(uv: vec2f) -> vec3f {
    let t = 1.0 / vec2f(textureDimensions(wider));
    var c = textureSampleLevel(wider, linear_clamp, uv, 0.0).rgb * 4.0;
    for (var i = 0; i < 4; i++) {
        let s = select(-1.0, 1.0, (i & 1) == 1);
        let o = select(vec2f(s, 0.0), vec2f(0.0, s), i >= 2);
        c += textureSampleLevel(wider, linear_clamp, uv + t * o, 0.0).rgb * 2.0;
        c += textureSampleLevel(wider, linear_clamp, uv + t * vec2f(s, select(-1.0, 1.0, i >= 2)), 0.0).rgb;
    }
    return c / 16.0;
}

@fragment
fn glare_up_fs(in: Fullscreen) -> @location(0) vec4f {
    return vec4f(mix(at(in.uv), tent(in.uv), GLARE_WIDE), 1.0);
}
