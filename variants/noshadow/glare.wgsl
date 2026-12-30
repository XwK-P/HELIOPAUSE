// The veil of light an eye or a lens scatters around everything it sees, in proportion to its brightness.
// Halved again and again, then added back up. No threshold, and no light is made or lost.
//!include frame

@group(1) @binding(0) var source: texture_2d<f32>;
@group(1) @binding(1) var other: texture_2d<f32>;
@group(1) @binding(2) var result: texture_storage_2d<rgba16float, write>;

fn at(uv: vec2f) -> vec3f { return textureSampleLevel(source, linear_clamp, uv, 0.0).rgb; }

// The middle of a pixel of the result.
fn middle(id: vec3u) -> vec2f { return (vec2f(id.xy) + 0.5) / vec2f(textureDimensions(result)); }

fn halved(uv: vec2f) -> vec3f {
    let t = 1.0 / vec2f(textureDimensions(source));
    var c = at(uv) * 0.125;
    c += (at(uv + t * vec2f(-2.0, -2.0)) + at(uv + t * vec2f(2.0, -2.0)) + at(uv + t * vec2f(-2.0, 2.0)) + at(uv + t * vec2f(2.0, 2.0))) * 0.03125;
    c += (at(uv + t * vec2f(0.0, -2.0)) + at(uv + t * vec2f(-2.0, 0.0)) + at(uv + t * vec2f(2.0, 0.0)) + at(uv + t * vec2f(0.0, 2.0))) * 0.0625;
    c += (at(uv + t * vec2f(-1.0, -1.0)) + at(uv + t * vec2f(1.0, -1.0)) + at(uv + t * vec2f(-1.0, 1.0)) + at(uv + t * vec2f(1.0, 1.0))) * 0.125;
    return c;
}

@compute @workgroup_size(8, 8)
fn glare_down(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(result)) { return; }
    textureStore(result, id.xy, vec4f(halved(middle(id)), 1.0));
}

// The mean of 4 by 4 pixels, which misses none.
@compute @workgroup_size(8, 8)
fn glare_quarter(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(result)) { return; }
    let uv = middle(id);
    let t = 1.0 / vec2f(textureDimensions(source));
    let light = at(uv + t * vec2f(-1.0, -1.0)) + at(uv + t * vec2f(1.0, -1.0)) + at(uv + t * vec2f(-1.0, 1.0)) + at(uv + t * vec2f(1.0, 1.0));
    textureStore(result, id.xy, vec4f(0.25 * light, 1.0));
}

// How far the fire has moved across the picture since the last frame, as a share of the picture's size.
fn fire_moved() -> vec2f {
    let now = frame.view_proj_steady * vec4f(frame.impact, 1.0);
    let was = frame.prev_view_proj * vec4f(frame.impact, 1.0);
    if min(now.w, was.w) <= 0.0 { return vec2f(1.0); }
    return 0.5 * (now.xy / now.w - was.xy / was.w);
}

// Mixed with what was there, the `other` image, so that a speck that falls between pixels in one frame doesn't make the
// veil flicker. That was stored at the last frame's exposure. It counts for nothing after a cut, and for less where the
// camera moves on, or the old veil would hang behind.
@compute @workgroup_size(8, 8)
fn glare_settle(@builtin(global_invocation_id) id: vec3u) {
    let cells = textureDimensions(result);
    if any(id.xy >= cells) { return; }
    var light = halved(middle(id));
    if frame.prev_exposure > 0.0 {
        let kept = 0.8 * exp(-length(fire_moved() * vec2f(cells)));
        light = light * (1.0 - kept) + textureLoad(other, id.xy, 0).rgb * (kept * min(frame.exposure / frame.prev_exposure, 1.25));
    }
    textureStore(result, id.xy, vec4f(light, 1.0));
}

// Adds the wider veil, the `other` image, to this one. `GLARE_WIDE` is the share handed on to wider scales.
const GLARE_WIDE: f32 = 0.62;

fn tent(uv: vec2f) -> vec3f {
    let t = 1.0 / vec2f(textureDimensions(other));
    var c = textureSampleLevel(other, linear_clamp, uv, 0.0).rgb * 4.0;
    for (var i = 0; i < 4; i++) {
        let s = select(-1.0, 1.0, (i & 1) == 1);
        let o = select(vec2f(s, 0.0), vec2f(0.0, s), i >= 2);
        c += textureSampleLevel(other, linear_clamp, uv + t * o, 0.0).rgb * 2.0;
        c += textureSampleLevel(other, linear_clamp, uv + t * vec2f(s, select(-1.0, 1.0, i >= 2)), 0.0).rgb;
    }
    return c / 16.0;
}

@compute @workgroup_size(8, 8)
fn glare_up(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(result)) { return; }
    let uv = middle(id);
    textureStore(result, id.xy, vec4f(mix(at(uv), tent(uv), GLARE_WIDE), 1.0));
}
