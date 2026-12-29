// Adds the air that the fire lights to both parts of the picture that steam_march.wgsl drew. How much light a stretch of
// air sends is known exactly. How much of it lies in shadow comes from the nearest rays of steam_air_share.wgsl. Where
// rays are few, those that stand out from all their neighbors are evened out first.
//!include frame
//!include steam_read
//!include air

@group(1) @binding(0) var part_front: texture_2d<f32>;
@group(1) @binding(1) var part_back: texture_2d<f32>;
@group(1) @binding(2) var part_span: texture_2d<f32>;
@group(1) @binding(3) var part_share: texture_2d<f32>;
@group(1) @binding(4) var lit_front: texture_storage_2d<rgba16float, write>;
@group(1) @binding(5) var lit_back: texture_storage_2d<rgba16float, write>;

fn stretch(origin: vec3f, dir: vec3f, a: f32, b: f32, steam_at: f32, open: f32) -> f32 {
    let first = select(b, clamp(steam_at, a, b), steam_at > 0.0);
    var light = fire_air(origin, dir, a, first);
    if first < b && open > 0.05 { light += open * fire_air(origin, dir, first, b); }
    return light;
}

// What the close looks found around `pixel`, out to `wide` of them to each side, for a ray through `reach` meters of air.
fn share_around(pixel: vec2i, reach: f32, wide: i32) -> vec2f {
    let last = vec2i(textureDimensions(part_share)) - 1;
    let at = (vec2f(pixel) + 0.5) * 0.25 - 0.5;
    var share = vec2f(0.0);
    var total = 0.0;
    for (var y = -wide; y <= wide; y++) {
        for (var x = -wide; x <= wide; x++) {
            let q = vec2i(round(at)) + vec2i(x, y);
            let s = textureLoad(part_share, clamp(q, vec2i(0), last), 0);
            let side = max(f32(wide) + 0.5 - abs(vec2f(q) - at), vec2f(0.0));
            let w = side.x * side.y / (0.05 + abs(s.z - reach) / max(reach, 1.0));
            share += w * s.xy;
            total += w;
        }
    }
    return share / total;
}

struct Parts { front: vec4f, back: vec4f }

// Both parts of the picture at `pixel`, held to what the rays beside it found that end about as far away. Where fast
// steam passes, no earlier picture fills in between the few rays of this one, and each that just met a wisp or just
// missed it would stand alone as a grain.
fn among_others(pixel: vec2i, end: f32) -> Parts {
    let own = Parts(textureLoad(part_front, pixel, 0), textureLoad(part_back, pixel, 0));
    if frame.every_ray <= 1u { return own; }
    let last = vec2i(textureDimensions(part_front)) - 1;
    var sum = Parts();
    var squares = Parts();
    var count = 0.0;
    for (var k = 0; k < 9; k++) {
        let q = clamp(pixel + vec2i(k % 3, k / 3) - 1, vec2i(0), last);
        if k == 4 || abs(textureLoad(part_span, q, 0).x - end) > 0.1 * end { continue; }
        let front = textureLoad(part_front, q, 0);
        let back = textureLoad(part_back, q, 0);
        sum = Parts(sum.front + front, sum.back + back);
        squares = Parts(squares.front + front * front, squares.back + back * back);
        count += 1.0;
    }
    // Beside a thin beam, too few rays go as far to tell.
    if count < 3.0 { return own; }
    return Parts(held(own.front, sum.front / count, squares.front / count), held(own.back, sum.back / count, squares.back / count));
}

const APART: f32 = 0.8;     // from the others' mean, in standard deviations. Tuned by judgment.
fn held(own: vec4f, mean: vec4f, square: vec4f) -> vec4f {
    let spread = APART * sqrt(max(square - mean * mean, vec4f(0.0)));
    return clamp(own, mean - spread, mean + spread);
}

@compute @workgroup_size(8, 8, 1)
fn smooth_air(@builtin(global_invocation_id) id: vec3u) {
    let n = vec2i(textureDimensions(lit_front));
    let pixel = vec2i(id.xy);
    if any(pixel >= n) { return; }
    let span = textureLoad(part_span, pixel, 0);
    let parts = among_others(pixel, span.x);
    let steam_front = parts.front;
    let steam_back = parts.back;
    if frame.emitter_count == 0u || frame.haze <= 0.0 {
        textureStore(lit_front, pixel, steam_front);
        textureStore(lit_back, pixel, steam_back);
        return;
    }
    let reach = open_air(span);
    // Where every pixel has a ray of its own, the close looks lie twice as near to each other on the screen, and more of
    // them are taken together. Fewer would show as a weave in the first pictures of a fire.
    var share: vec2f;
    if f32(n.x) >= frame.size.x { share = share_around(pixel, reach, 2); } else { share = share_around(pixel, reach, 1); }

    var color = vec3f(0.0);
    for (var i = 0u; i < frame.emitter_count; i++) { color += frame.emitters[i].intensity; }
    color *= frame.haze * frame.exposure / max(luminance(color), 1e-6);
    let dir = view_ray((vec2f(pixel) + 0.5 + frame.ray_corner) / vec2f(n));
    let split = clamp(max(fire_split(frame.camera, dir), air_begins(dir)), 0.0, span.x);
    let front = stretch(frame.camera, dir, min(air_begins(dir), split), split, span.y, steam_front.a);
    let back = stretch(frame.camera, dir, split, span.x, span.z, steam_back.a);
    textureStore(lit_front, pixel, steam_front + vec4f(within_range(color * (front * share.x)), 0.0));
    textureStore(lit_back, pixel, steam_back + vec4f(within_range(color * (back * share.y)), 0.0));
}
