// How much of the fire's light on the air really arrives, and how much the stand and the steam keep from it. One ray
// in 4 by 4 of those that steam_march.wgsl followed is looked along closely: many rays with one look each would leave
// the sky full of specks in the first pictures of a fire. steam_air_smooth.wgsl fills in the rest.
//!include frame
//!include steam_read
//!include light
//!include air

@group(1) @binding(0) var part_front: texture_2d_array<f32>;
@group(1) @binding(1) var part_back: texture_2d_array<f32>;
@group(1) @binding(2) var part_span: texture_2d_array<f32>;
@group(1) @binding(3) var shadow_maps: texture_depth_2d_array;
@group(1) @binding(4) var shadow_sampler: sampler_comparison;
@group(1) @binding(5) var out_share: texture_storage_2d<rgba16float, write>;
@group(1) @binding(6) var<uniform> effort: Effort;

struct Effort { steps: u32, scale: u32, turn: u32, spare: u32 }

const LOOKS: u32 = 8u;      // along each stretch of air, for each part of the fire

// The fire's light on the air between `a` and `b`: as if nothing stood in the way, and what arrives.
fn stretch(origin: vec3f, dir: vec3f, a: f32, b: f32, dice: vec4f) -> vec2f {
    let end = min(b, AIR_REACH);
    if end <= a { return vec2f(0.0); }
    var light = vec2f(0.0);
    for (var c = 0u; c < 4u; c++) {
        let w = passing(steam.clusters[c].xyz, origin, dir, a, end);
        let i = vec4u(2u, 6u, 8u, 9u)[c];
        var seen = 0.0;
        for (var k = 0u; k < LOOKS; k++) {
            let p = origin + dir * place_along(w, (f32(k) + dice.x) / f32(LOOKS));
            let spread = fract(dice.yzw + f32(k) * vec3f(0.754877666, 0.569840291, 0.618033989));
            seen += emitter_visibility(i, p, spread * 2.0 - 1.0) * steam_shadow(i, p);
        }
        light += steam.clusters[c].w * airlight(w) * vec2f(1.0, seen / f32(LOOKS));
    }
    return light;
}

// The share for one part of the picture, whose steam begins at `first`, if at all, and lets `open` through.
fn arriving(origin: vec3f, dir: vec3f, a: f32, b: f32, first: f32, open: f32, dice: vec4f) -> f32 {
    let steam_at = select(b, clamp(first, a, b), first > 0.0);
    var light = stretch(origin, dir, a, steam_at, dice);
    if steam_at < b && open > 0.05 { light += open * stretch(origin, dir, steam_at, b, dice); }
    return light.y / max(light.x, 1e-9);
}

@compute @workgroup_size(8, 8, 1)
fn share_air(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= textureDimensions(out_share)) { return; }
    let n = (vec2u(frame.size) + effort.scale - 1u) / effort.scale;
    var place = vec2u(frame.index, frame.index >> 2u) & vec2u(3u);
    if frame.ray_all == 0u { place = ray_of_turn(frame.index & 3u) + (vec2u(frame.ray_turn, frame.ray_turn >> 1u) & vec2u(1u)) * 2u; }
    // At the edge the nearest whole block, whose rays have all been followed.
    var pixel = id.xy * 4u * WIDE + place;
    pixel -= (max(pixel, n - 1u) - (n - 1u) + 1u) / 2u * 2u;
    let turn = turn_of_ray(pixel);
    let span = textureLoad(part_span, pixel / 2u, turn, 0);
    if frame.emitter_count == 0u || frame.haze <= 0.0 {
        textureStore(out_share, id.xy, vec4f(0.0, 0.0, span.x, 0.0));
        return;
    }
    let dir = view_ray((vec2f(pixel) + 0.5 + corner_of_block()) / vec2f(n));
    let start = air_begins(dir);
    let split = clamp(max(fire_split(frame.camera, dir), start), 0.0, span.x);
    // Any 3 by 3 neighbors start their looks at evenly spread places, so steam_air_smooth.wgsl finds one answer.
    let even = fract(52.9829189 * fract(dot(vec2f(id.xy), vec2f(0.06711056, 0.00583715))) + 0.618034 * f32(frame.index & 63u));
    let dice = vec4f(even, pixel_noise(id.xy).yzw);
    let front = arriving(frame.camera, dir, min(start, split), split, span.y, textureLoad(part_front, pixel / 2u, turn, 0).a, dice);
    let back = arriving(frame.camera, dir, split, span.x, span.z, textureLoad(part_back, pixel / 2u, turn, 0).a, dice);
    textureStore(out_share, id.xy, vec4f(front, back, open_air(span), 0.0));
}
