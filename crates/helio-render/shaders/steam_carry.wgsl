// What the picture needs beside the flow itself: how far the air has carried each layer of detail,
// and a smooth, slightly widened map of how thick the steam is around each place.
//!include steam_grid

@group(0) @binding(0) var<uniform> steam: Steam;
@group(0) @binding(1) var linear_clamp: sampler;
@group(1) @binding(0) var flow: texture_3d<f32>;
@group(1) @binding(1) var old_a: texture_3d<f32>;
@group(1) @binding(2) var old_b: texture_3d<f32>;
@group(1) @binding(3) var out_a: texture_storage_3d<rgba16float, write>;
@group(1) @binding(4) var out_b: texture_storage_3d<rgba16float, write>;
@group(1) @binding(5) var rough: texture_3d<f32>;

// Distance traveled since the layer was laid down. Fresh air from outside has come with the wind.
fn carried(old: texture_3d<f32>, start_at: vec3f, moved: vec3f, age: f32) -> vec3f {
    if age <= steam.dt { return moved; }
    let uv = grid_uv(start_at);
    let inside = all(uv >= vec3f(0.0)) && all(uv <= vec3f(1.0));
    let before = select(wind_at(start_at.y) * (age - steam.dt), textureSampleLevel(old, linear_clamp, uv, 0.0).xyz, inside);
    return before + moved;
}

// The flow averaged over the size of the billows there: what is finer would only shear them to threads.
fn around(p: vec3f) -> vec3f {
    let r = 0.05 * length(p - steam.exit) + 0.3;
    var sum = vec3f(0.0);
    for (var k = 0; k < 4; k++) {
        let corner = vec3f(f32((k & 1) * 2 - 1), f32((k >> 1) * 2 - 1), f32(((k ^ (k >> 1)) & 1) * 2 - 1));
        sum += textureSampleLevel(flow, linear_clamp, grid_uv(p + corner * r), 0.0).xyz;
    }
    return 0.25 * sum;
}

@compute @workgroup_size(4, 4, 4)
fn carry(@builtin(global_invocation_id) id: vec3u) {
    let n = textureDimensions(out_a);
    if any(id >= n) { return; }
    let uv = (vec3f(id) + 0.5) / vec3f(n);
    let p = grid_point(uv);
    let v = around(p);
    let moved = v * steam.dt;
    var a = carried(old_a, p - moved, moved, steam.layer_age.x);
    var b = carried(old_b, p - moved, moved, steam.layer_age.y);
    // Steam leaving the bucket has come along the exhaust, not out of the plate behind it.
    let behind = smoothstep(steam.exit.x + 2.5, steam.exit.x + 0.5, p.x) * smoothstep(4.0, 2.0, length(p - steam.exit));
    a = mix(a, v * steam.layer_age.x, behind);
    b = mix(b, v * steam.layer_age.y, behind);
    textureStore(out_a, id, vec4f(a, 0.0));
    textureStore(out_b, id, vec4f(b, 0.0));
}

const FULL: f32 = 1.9;     // blocks inside the cloud are uneven, and still count as full

// Thickest steam in a block of 4 cells, and the average.
@compute @workgroup_size(4, 4, 4)
fn thickest(@builtin(global_invocation_id) id: vec3u) {
    let n = textureDimensions(out_a);
    if any(id >= n) { return; }
    var most = 0.0;
    var sum = 0.0;
    for (var k = 0u; k < 8u; k++) {
        let at = vec3f(id * 4u) + vec3f(vec3u(k & 1u, (k >> 1u) & 1u, k >> 2u)) * 2.0 + 1.0;
        let w = abs(textureSampleLevel(flow, linear_clamp, at / steam.cells, 0.0).w);
        most = max(most, w);
        sum += w;
    }
    // y: how much of the block is steam.
    textureStore(out_a, id, select(vec4f(0.0), vec4f(most, sum / 8.0 / most, 0.0, 0.0), most > 0.002));
}

// x: smooth level of the steam nearby. y: the most there can be within a block, for skipping.
// z: how full the surroundings are, from 0 outside over 0.5 at the cloud's surface to 1 inside. It changes
// over several cells where the flow itself changes over one, and so gives the billows room to stand out.
@compute @workgroup_size(4, 4, 4)
fn widen(@builtin(global_invocation_id) id: vec3u) {
    let n = vec3i(textureDimensions(out_a));
    if any(vec3i(id) >= n) { return; }
    var sum = vec2f(0.0);
    var most = 0.0;
    for (var k = 0; k < 27; k++) {
        let o = vec3i(k % 3, (k / 3) % 3, k / 9) - 1;
        let c = textureLoad(rough, clamp(vec3i(id) + o, vec3i(0), n - 1), 0).xy;
        let w = vec3f(2.0) - vec3f(abs(o));
        sum += c * w.x * w.y * w.z / 64.0;
        most = max(most, c.x);
    }
    textureStore(out_a, id, vec4f(sum.x, most, min(sum.y * FULL, 1.0), 0.0));
}
