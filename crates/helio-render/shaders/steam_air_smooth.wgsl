// Air that the fire lights, for both parts of the picture that steam_march.wgsl drew. How much light a stretch of
// air sends is known exactly. How much of it lies in shadow each ray guessed with a few looks, so in the first
// frames of a fire the guesses would stand in the air as specks. Here neighbors settle on one share.
//!include frame
//!include steam_read
//!include air

@group(1) @binding(0) var part_front: texture_2d<f32>;
@group(1) @binding(1) var part_back: texture_2d<f32>;
@group(1) @binding(2) var part_span: texture_2d<f32>;
@group(1) @binding(3) var part_moved: texture_2d<f32>;
@group(1) @binding(4) var air_front: texture_storage_2d<rgba16float, write>;
@group(1) @binding(5) var air_back: texture_storage_2d<rgba16float, write>;

// Where the open air along a ray ends: at the steam or at a surface.
fn open_air(span: vec4f) -> f32 {
    let first = select(select(span.x, span.z, span.z > 0.0), span.y, span.y > 0.0);
    return min(first, AIR_REACH);
}

fn stretch(origin: vec3f, dir: vec3f, a: f32, b: f32, steam_at: f32, open: f32) -> f32 {
    let first = select(b, clamp(steam_at, a, b), steam_at > 0.0);
    var light = fire_air(origin, dir, a, first);
    if first < b && open > 0.05 { light += open * fire_air(origin, dir, first, b); }
    return light;
}

@compute @workgroup_size(8, 8, 1)
fn smooth_air(@builtin(global_invocation_id) id: vec3u) {
    let n = vec2i(textureDimensions(air_front));
    let pixel = vec2i(id.xy);
    if any(pixel >= n) { return; }
    if frame.emitter_count == 0u || frame.haze <= 0.0 {
        textureStore(air_front, pixel, vec4f(0.0));
        textureStore(air_back, pixel, vec4f(0.0));
        return;
    }
    let span = textureLoad(part_span, pixel, 0);
    let reach = open_air(span);
    var share = vec2f(0.0);
    var total = 0.0;
    for (var y = -3; y <= 3; y++) {
        for (var x = -3; x <= 3; x++) {
            let q = clamp(pixel + vec2i(x, y), vec2i(0), n - 1);
            let s = textureLoad(part_span, q, 0);
            let w = 1.0 / (0.05 + abs(open_air(s) - reach) / max(reach, 1.0));
            share += w * vec2f(s.w, textureLoad(part_moved, q, 0).w);
            total += w;
        }
    }
    share /= total;

    var color = vec3f(0.0);
    for (var i = 0u; i < frame.emitter_count; i++) { color += frame.emitters[i].intensity; }
    color *= frame.haze * frame.exposure / max(luminance(color), 1e-6);
    let dir = view_ray((vec2f(pixel) + 0.5 + corner_of_block()) / vec2f(n));
    let split = clamp(max(fire_split(frame.camera, dir), air_begins(dir)), 0.0, span.x);
    let front = stretch(frame.camera, dir, min(air_begins(dir), split), split, span.y, textureLoad(part_front, pixel, 0).a);
    let back = stretch(frame.camera, dir, split, span.x, span.z, textureLoad(part_back, pixel, 0).a);
    textureStore(air_front, pixel, vec4f(within_range(color * (front * share.x)), 0.0));
    textureStore(air_back, pixel, vec4f(within_range(color * (back * share.y)), 0.0));
}
