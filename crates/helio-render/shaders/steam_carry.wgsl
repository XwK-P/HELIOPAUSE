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

// How badly the flow has drawn a layer out of shape at `uv`: 0 as laid down, 1 no longer any use.
fn torn(old: texture_3d<f32>, uv: vec3f, age: f32) -> f32 {
    if age <= steam.dt { return 0.0; }
    let n = vec3f(textureDimensions(old));
    var j = mat3x3f(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0);
    for (var a = 0; a < 3; a++) {
        var o = vec3f(0.0);
        o[a] = 1.0 / n[a];
        let low = clamp(uv - o, 0.5 / n, 1.0 - 0.5 / n);
        let high = clamp(uv + o, 0.5 / n, 1.0 - 0.5 / n);
        let gap = max(grid_point(high)[a] - grid_point(low)[a], 1e-3);
        j[a] -= (textureSampleLevel(old, linear_clamp, high, 0.0).xyz - textureSampleLevel(old, linear_clamp, low, 0.0).xyz) / gap;
    }
    // The longest stretch in any direction, from the length of the inverse.
    let across = mat3x3f(cross(j[1], j[2]), cross(j[2], j[0]), cross(j[0], j[1]));
    let square = dot(across[0], across[0]) + dot(across[1], across[1]) + dot(across[2], across[2]);
    return smoothstep(TORN_FROM, TORN_AT, sqrt(square / 3.0) / max(abs(dot(j[0], across[0])), 0.02));
}
const TORN_FROM: f32 = 1.8;
const TORN_AT: f32 = 4.0;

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
    let before = clamp(grid_uv(p - moved), vec3f(0.0), vec3f(1.0));
    textureStore(out_a, id, vec4f(a, torn(old_a, before, steam.layer_age.x)));
    textureStore(out_b, id, vec4f(b, torn(old_b, before, steam.layer_age.y)));
}

const FULL: f32 = 1.9;     // blocks inside the cloud are uneven, and still count as full

// Thickest steam in a block of 4 cells, and the average.
@compute @workgroup_size(4, 4, 4)
fn thickest(@builtin(global_invocation_id) id: vec3u) {
    let n = textureDimensions(out_a);
    if any(id >= n) { return; }
    var most = 0.0;
    var sum = 0.0;
    // Each look lies between the flow's own cells and finds the mean of eight.
    let side = u32(round(2.0 * steam.flow_cells.x / steam.cells.x));
    let looks = side * side * side;
    for (var k = 0u; k < looks; k++) {
        let at = vec3f(id * 4u) + (vec3f(vec3u(k % side, k / side % side, k / side / side)) + 0.5) * (4.0 / f32(side));
        let w = abs(textureSampleLevel(flow, linear_clamp, at / steam.cells, 0.0).w);
        most = max(most, w);
        sum += w;
    }
    // y: how much of the block is steam.
    textureStore(out_a, id, select(vec4f(0.0), vec4f(most, sum / f32(looks) / most, 0.0, 0.0), most > 0.002));
}

// x: smooth level of the steam nearby. y: the most there can be within a block, for skipping.
// z: how full the surroundings are, from 0 outside over 0.5 at the cloud's surface to 1 inside. It changes
// over several cells where the flow itself changes over one, and so gives the billows room to stand out.
// The other image points into the cloud, with length 1 at its surface and 0 where there is none nearby.
@compute @workgroup_size(4, 4, 4)
fn widen(@builtin(global_invocation_id) id: vec3u) {
    let n = vec3i(textureDimensions(out_a));
    if any(vec3i(id) >= n) { return; }
    var sum = vec2f(0.0);
    var most = 0.0;
    var slope = vec3f(0.0);
    for (var k = 0; k < 27; k++) {
        let o = vec3i(k % 3, (k / 3) % 3, k / 9) - 1;
        let c = textureLoad(rough, clamp(vec3i(id) + o, vec3i(0), n - 1), 0).xy;
        let w = vec3f(2.0) - vec3f(abs(o));
        sum += c * w.x * w.y * w.z / 64.0;
        most = max(most, c.x);
        slope += c.y * vec3f(o) * (w.yzx * w.zxy) / 32.0;    // change of fullness from one block to the next
    }
    let block = cell_size(grid_point((vec3f(id) + 0.5) / vec3f(n)));
    let steep = slope / block * min(block.x, min(block.y, block.z));
    textureStore(out_b, id, vec4f(steep / max(length(steep), 1e-6) * smoothstep(0.04, 0.16, length(slope)), 0.0));
    textureStore(out_a, id, vec4f(sum.x, most, min(sum.y * FULL, 1.0), 0.0));
}
