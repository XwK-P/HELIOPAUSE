// Lights the cloud on a grid of half the flow's resolution.
// Light that goes straight on is followed toward each part of the fire and each lamp.
// Light that has been scattered spreads by diffusion, solved a little further each frame.
// Water droplets throw light forward, so a path keeps its direction for several scatterings:
// SIMILAR is the share of the extinction that really turns light around.
//!include frame
//!include steam_density

@group(1) @binding(0) var<uniform> steam: Steam;
@group(1) @binding(1) var<storage, read> axes: array<vec4f>;
@group(1) @binding(2) var flow: texture_3d<f32>;
@group(1) @binding(3) var cover: texture_3d<f32>;
@group(1) @binding(4) var shadow_maps: texture_depth_2d_array;
@group(1) @binding(5) var shadow_sampler: sampler_comparison;
@group(1) @binding(6) var<storage, read_write> spread: array<vec4f>;   // scattered light, lux; reduced extinction
@group(2) @binding(0) var body: texture_3d<f32>;
@group(2) @binding(1) var direct: texture_3d<f32>;
@group(2) @binding(2) var out_a: texture_storage_3d<rgba16float, write>;
@group(2) @binding(3) var out_b: texture_storage_3d<rgba16float, write>;
@group(2) @binding(4) var out_c: texture_storage_3d<rgba16float, write>;
@group(2) @binding(5) var drift_a: texture_3d<f32>;
@group(2) @binding(6) var drift_b: texture_3d<f32>;
@group(2) @binding(7) var billows: texture_3d<f32>;
@group(2) @binding(8) var toward: texture_3d<f32>;
@group(2) @binding(9) var inward: texture_3d<f32>;
@group(2) @binding(10) var shadow: texture_3d<f32>;
//!include light

const SIMILAR: f32 = 0.11;
const SWALLOWED: f32 = 0.004;   // share of the turned light lost to soot and dark water
const LEAK: f32 = 0.045;        // how fast light is lost on its way through clear air to other steam, 1/m
const GROUND: f32 = 0.3;        // share of light that sand and concrete throw back
const CLEAR: f32 = 0.15;        // least extinction the diffusion works with, 1/m

fn place(id: vec3u) -> vec3f { return grid_point((vec3f(id) + 0.5) / steam.light_cells); }
fn outside(id: vec3u) -> bool { return any(id >= vec3u(steam.light_cells)); }

@compute @workgroup_size(4, 4, 4)
fn thicken(@builtin(global_invocation_id) id: vec3u) {
    if outside(id) { return; }
    let uv = (vec3f(id) + 0.5) / steam.light_cells;
    let edge = 1.0 - near_edge(uv);
    let s = steam_at(uv);
    textureStore(out_a, id, vec4f(mean_extinction(place(id), Steamy(s.share * edge, s.level, s.fill * edge, s.flow)), 0.0, 0.0, 0.0));
}

// Light left after crossing the steam between `p` and `light`.
fn through(p: vec3f, light: vec3f, steps: i32) -> f32 {
    let path = light - p;
    let far = length(path);
    var depth = 0.0;
    var before = 0.0;
    for (var k = 0; k < steps; k++) {
        let s = pow((f32(k) + 1.0) / f32(steps), 1.6);
        let uv = grid_uv(p + path * (0.5 * (s + before)));
        if all(uv >= vec3f(0.0)) && all(uv <= vec3f(1.0)) {
            depth += textureSampleLevel(body, linear_clamp, uv, 0.0).x * (s - before) * far;
        }
        before = s;
    }
    return exp(-depth * SIMILAR);
}

// How much of the light from each part of the fire the steam lets through to here.
@compute @workgroup_size(4, 4, 4)
fn shade(@builtin(global_invocation_id) id: vec3u) {
    if outside(id) { return; }
    let p = place(id);
    var share = vec4f(1.0);
    if frame.emitter_count > 0u {
        for (var c = 0; c < 4; c++) { share[c] = through(p, steam.clusters[c].xyz, 14); }
    }
    textureStore(out_a, id, share);
}

// The light that comes straight here, and where it comes from on the whole.
@compute @workgroup_size(4, 4, 4)
fn shine(@builtin(global_invocation_id) id: vec3u) {
    if outside(id) { return; }
    // Where no steam is near, nobody asks for it. The ground throws light back up everywhere.
    if id.y > 0u && textureSampleLevel(cover, linear_clamp, (vec3f(id) + 0.5) / steam.light_cells, 0.0).y <= 0.0 {
        textureStore(out_b, id, vec4f(0.0));
        textureStore(out_c, id, vec4f(0.0));
        return;
    }
    let p = place(id);
    let share = textureLoad(shadow, id, 0);
    var light = vec3f(0.0);
    var toward = vec3f(0.0);
    var bright = 0.0;
    let least = 0.25 * dot(cell_size(p), cell_size(p));
    for (var i = 0u; i < frame.emitter_count; i++) {
        let e = frame.emitters[i];
        let to = e.position - p;
        let r2 = max(dot(to, to), max(e.radius * e.radius, least));
        let lux = e.intensity * share[fire_part(i)] * emitter_visibility(i, p, vec3f(0.0)) / r2;
        let y = luminance(lux);
        light += lux;
        toward += to / sqrt(max(dot(to, to), 1e-4)) * y;
        bright += y;
    }
    for (var i = 0u; i < frame.lamp_count; i++) {
        let to = frame.lamps[i].position - p;
        // A cell beside a lamp stands for air much farther from it.
        let beam = lamp_beam(i, p) / max(dot(to, to), 25.0);
        if luminance(beam) < 0.02 { continue; }
        let lux = beam * lamp_visibility(i, p, vec2f(0.0)) * through(p, frame.lamps[i].position, 8);
        light += lux;
        toward += normalize(to) * luminance(lux);
        bright += luminance(lux);
    }
    textureStore(out_b, id, vec4f(min(light * frame.exposure, vec3f(6.0e4)), 0.0));
    textureStore(out_c, id, vec4f(toward / max(bright, 1e-9), 0.0));
}

fn index(id: vec3u, n: vec3u) -> u32 { return id.x + n.x * (id.y + n.y * id.z); }

@compute @workgroup_size(4, 4, 4)
fn settle(@builtin(global_invocation_id) id: vec3u) {
    if outside(id) { return; }
    let n = vec3u(steam.light_cells);
    let i = index(id, n);
    // The sweeps go on from the last picture's light, scaled as all the light has changed since.
    spread[i] = vec4f(spread[i].rgb * frame.kindled, textureLoad(body, id, 0).x * SIMILAR);
}

fn spreading(turned: f32) -> f32 { return 1.0 / (3.0 * max(turned, CLEAR)); }

fn scatter(half_id: vec3u, color: u32) {
    let id = vec3u(half_id.x * 2u + ((half_id.y + half_id.z + color) & 1u), half_id.yz);
    if outside(id) { return; }
    let n = vec3u(steam.light_cells);
    let full = vec3u(steam.cells);
    let start = full.x + full.y + full.z;
    let x = axes[start + id.x];
    let y = axes[start + n.x + id.y];
    let z = axes[start + n.x + n.y + id.z];
    let i = index(id, n);
    let here = spread[i];
    let d = spreading(here.w);
    let low = vec3f(x.z, y.z, z.z);
    let high = vec3f(x.w, y.w, z.w);
    var sum = vec3f(0.0);
    var total = 0.0;
    let stride = vec3u(1u, n.x, n.x * n.y);
    for (var a = 0; a < 3; a++) {
        if id[a] > 0u {
            let s = spread[i - stride[a]];
            let k = low[a] * 0.5 * (d + spreading(s.w));
            sum += k * s.rgb;
            total += k;
        }
        if id[a] + 1u < n[a] {
            let s = spread[i + stride[a]];
            let k = high[a] * 0.5 * (d + spreading(s.w));
            sum += k * s.rgb;
            total += k;
        }
    }
    let thin = 1.0 - smoothstep(0.02, 0.14, here.w);
    // The wet ground takes most of what falls on it.
    let leak = LEAK * thin + select(0.0, 0.35 / y.y, id.y == 0u);
    let sky = 2.0 * frame.sky_light;
    let straight = textureLoad(direct, id, 0).rgb / max(frame.exposure, 1e-9);
    var source = straight * here.w + sky * LEAK * thin;
    // What the lit ground throws back up is most of the light on the side that faces away from the fire.
    if id.y == 0u { source += GROUND * straight * max(textureLoad(toward, id, 0).y, 0.0) / y.y; }
    let value = (sum + source) / (total + leak + here.w * SWALLOWED);
    spread[i] = vec4f(max(mix(here.rgb, value, 1.6), vec3f(0.0)), here.w);
}

@compute @workgroup_size(4, 4, 4)
fn scatter_red(@builtin(global_invocation_id) id: vec3u) { scatter(id, 0u); }

@compute @workgroup_size(4, 4, 4)
fn scatter_black(@builtin(global_invocation_id) id: vec3u) { scatter(id, 1u); }

// Net flow of light at a cell, lux: straight from the fire and lamps, and down the slope of the scattered
// light. Its length over the most there could be tells how one-sided the light is.
fn stream_of_light(id: vec3u, here: vec4f) -> vec3f {
    let n = vec3u(steam.light_cells);
    let i = index(id, n);
    let stride = vec3u(1u, n.x, n.x * n.y);
    var slope = vec3f(0.0);
    for (var a = 0; a < 3; a++) {
        let before = select(0u, 1u, id[a] > 0u);
        let after = select(0u, 1u, id[a] + 1u < n[a]);
        var step = vec3u(0u);
        step[a] = 1u;
        let gap = place(id + step * after)[a] - place(id - step * before)[a];
        slope[a] = (luminance(spread[i + stride[a] * after].rgb) - luminance(spread[i - stride[a] * before].rgb)) / gap;
    }
    let all_round = luminance(here.rgb);
    var down = slope * spreading(here.w);
    down *= min(1.0, 0.5 * all_round / max(length(down), 1e-9));
    let straight = luminance(textureLoad(direct, id, 0).rgb) / max(frame.exposure, 1e-9);
    return (down + textureLoad(toward, id, 0).xyz * straight) / max(0.5 * all_round + straight, 1e-9);
}

// Scattered light as brightness for the camera, and brightness times cover for surfaces to gather.
@compute @workgroup_size(4, 4, 4)
fn resolve(@builtin(global_invocation_id) id: vec3u) {
    if frame.index % 64u != 0u { return; }
    if outside(id) { return; }
    let s = spread[index(id, vec3u(steam.light_cells))];
    let glow = min(s.rgb * frame.exposure / (4.0 * PI), vec3f(6.0e4));
    textureStore(out_a, id, vec4f(glow, s.w));
    textureStore(out_c, id, vec4f(stream_of_light(id, s), 0.0));
    let size = dot(cell_size(place(id)), vec3f(2.0 / 3.0));
    let hidden = 1.0 - exp(-s.w / SIMILAR * size);
    let lit = glow + textureLoad(direct, id, 0).rgb / (4.0 * PI);
    textureStore(out_b, id, vec4f(lit * hidden, hidden));
}

@compute @workgroup_size(4, 4, 4)
fn gather(@builtin(global_invocation_id) id: vec3u) {
    if any(id >= textureDimensions(out_a)) { return; }
    let at = (vec3f(id) + 0.5) / vec3f(textureDimensions(out_a));
    // Two layers of cells in depth hide each other in part.
    let s = textureSampleLevel(body, linear_clamp, at, 0.0);
    let hidden = 1.0 - (1.0 - s.a) * (1.0 - s.a);
    textureStore(out_a, id, vec4f(s.rgb * hidden / max(s.a, 1e-4), hidden));
}
