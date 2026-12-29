// Adds air that the fire lights to both parts of the picture that steam_march.wgsl drew. How much light a stretch of
// air sends is known exactly. How much of it lies in shadow comes from the nearest rays of steam_air_share.wgsl.
//!include frame
//!include steam_read
//!include air

@group(1) @binding(0) var part_front: texture_2d_array<f32>;
@group(1) @binding(1) var part_back: texture_2d_array<f32>;
@group(1) @binding(2) var part_span: texture_2d_array<f32>;
@group(1) @binding(3) var part_share: texture_2d<f32>;
@group(1) @binding(4) var lit_front: texture_storage_2d<rgba16float, write>;
@group(1) @binding(5) var lit_back: texture_storage_2d<rgba16float, write>;
@group(1) @binding(6) var<uniform> effort: Effort;

struct Effort { steps: u32, scale: u32, turn: u32, spare: u32 }

fn stretch(origin: vec3f, dir: vec3f, a: f32, b: f32, steam_at: f32, open: f32) -> f32 {
    let first = select(b, clamp(steam_at, a, b), steam_at > 0.0);
    var light = fire_air(origin, dir, a, first);
    if first < b && open > 0.05 { light += open * fire_air(origin, dir, first, b); }
    return light;
}

// What the close looks found around `pixel`, out to `wide` of them to each side, for a ray through `reach` meters of air.
fn share_around(pixel: vec2i, reach: f32, wide: i32) -> vec2f {
    let last = vec2i(textureDimensions(part_share)) - 1;
    let at = (vec2f(pixel) + 0.5) * 0.25 / f32(WIDE) - 0.5;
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

@compute @workgroup_size(8, 8, 1)
fn smooth_air(@builtin(global_invocation_id) id: vec3u) {
    let n = vec2i((vec2u(frame.size) + effort.scale - 1u) / effort.scale);
    let pixel = vec2i(id.xy * 2u + ray_of_turn(effort.turn));
    if any(pixel >= n) { return; }
    let steam_front = textureLoad(part_front, id.xy, effort.turn, 0);
    let steam_back = textureLoad(part_back, id.xy, effort.turn, 0);
    if frame.emitter_count == 0u || frame.haze <= 0.0 {
        textureStore(lit_front, id.xy, steam_front);
        textureStore(lit_back, id.xy, steam_back);
        return;
    }
    let span = textureLoad(part_span, id.xy, effort.turn, 0);
    let reach = open_air(span);
    // Where every pixel has a ray of its own, the close looks lie twice as near to each other on the screen, and more of
    // them are taken together. Fewer would show as a weave in the first pictures of a fire.
    var share: vec2f;
    if f32(n.x) >= frame.size.x { share = share_around(pixel, reach, 2); } else { share = share_around(pixel, reach, 1); }

    var color = vec3f(0.0);
    for (var i = 0u; i < frame.emitter_count; i++) { color += frame.emitters[i].intensity; }
    color *= frame.haze * frame.exposure / max(luminance(color), 1e-6);
    let dir = view_ray((vec2f(pixel) + 0.5 + corner_of_block()) / vec2f(n));
    let split = clamp(max(fire_split(frame.camera, dir), air_begins(dir)), 0.0, span.x);
    let front = stretch(frame.camera, dir, min(air_begins(dir), split), split, span.y, steam_front.a);
    let back = stretch(frame.camera, dir, split, span.x, span.z, steam_back.a);
    textureStore(lit_front, id.xy, steam_front + vec4f(within_range(color * (front * share.x)), 0.0));
    textureStore(lit_back, id.xy, steam_back + vec4f(within_range(color * (back * share.y)), 0.0));
}
