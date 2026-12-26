// How thick the steam is, down to its finest billows.
// The including shader declares `flow`, `cover`, `drift_a`, `drift_b` and `billows`.
//!include steam_grid

const THICKNESS: f32 = 40.0;    // extinction of undiluted steam, 1/m
const DRY: f32 = 0.0035;        // steam this thin is dissolved by the air
const TILE: f32 = 13.0;         // size of the noise tile, m
const FINE: f32 = 5.3;          // the second look at the tile is this much finer

// Extinction, 1/m, where the share of source fluid is `w` and nearby it reaches `level`.
fn extinction(w: f32, level: f32, erode: f32, soft: f32) -> f32 {
    let ratio = abs(w) / (level + 1e-4);
    let kept = smoothstep(erode, erode + soft, ratio);
    let wet = max(abs(w) - DRY, 0.0) * kept;
    // Undiluted exhaust is too hot for droplets, so the core of the stream is clear.
    let hot = 1.0 - 0.97 * smoothstep(0.28, 0.55, w);
    let cold = select(1.0, 0.15, w < 0.0);
    return THICKNESS * wet * hot * cold / (1.0 + 3.0 * wet);
}

// Average over the billows, for light on the coarse grid.
fn mean_extinction(w: f32, level: f32) -> f32 { return extinction(w, level, 0.12, 0.5) * 0.85; }

struct Place { uv: vec3f, w: f32, level: f32, eddy: f32 }

// Size of the largest billows at `p`: small near the source, tens of meters far away.
fn eddy_size(p: vec3f) -> f32 {
    return 0.5 + 0.10 * length(max(abs(p - steam.exit) - vec3f(2.0, 1.0, 1.0), vec3f(0.0)));
}

fn billow_layer(q: vec3f, eddy: f32, blur: f32) -> vec2f {
    let lump = TILE / 5.0;
    let coarse = textureSampleLevel(billows, linear_repeat, q / TILE, log2(max(blur * f32(textureDimensions(billows).x) / TILE, 1.0)));
    let turned = vec3f(q.x * 0.8 + q.z * 0.6, q.y, q.z * 0.8 - q.x * 0.6) + 3.1;
    let fine = textureSampleLevel(billows, linear_repeat, turned * FINE / TILE, log2(max(blur * FINE * f32(textureDimensions(billows).x) / TILE, 1.0)));
    // Lumps larger than the local eddies fade out, smaller ones carry less.
    let sizes = lump * vec4f(1.0, 0.5, 0.25, 0.125);
    let small = sizes / FINE;
    var a = pow(sizes / eddy, vec4f(0.5)) * smoothstep(vec4f(2.2 * eddy), vec4f(0.8 * eddy), sizes);
    var b = pow(small / eddy, vec4f(0.5)) * smoothstep(vec4f(2.2 * eddy), vec4f(0.8 * eddy), small);
    a.w = 0.0;
    let total = dot(a, vec4f(1.0)) + dot(b, vec4f(1.0));
    return vec2f(dot(coarse, a) + dot(fine, b), total);
}

// 0 in the creases to 1 on the crests, carried by the flow. `blur` is the finest size worth showing.
fn billow(p: vec3f, uv: vec3f, eddy: f32, blur: f32) -> f32 {
    let w = steam.layer_weight;
    var sum = 0.0;
    if w.x > 0.02 {
        let n = billow_layer(p - textureSampleLevel(drift_a, linear_clamp, uv, 0.0).xyz + steam.layer_shift[0].xyz, eddy, blur);
        sum += w.x * (n.x / n.y - 0.67);
    }
    if w.y > 0.02 {
        let n = billow_layer(p - textureSampleLevel(drift_b, linear_clamp, uv, 0.0).xyz + steam.layer_shift[1].xyz, eddy, blur);
        sum += w.y * (n.x / n.y - 0.67);
    }
    return clamp(0.5 + sum / length(w) * 3.2, 0.0, 1.0);
}

// Extinction with every billow, and in y how far under the crests the point lies (1 is a crest).
fn detailed(p: vec3f, uv: vec3f, w: f32, level: f32, blur: f32) -> vec2f {
    let eddy = eddy_size(p);
    let n = billow(p, uv, eddy, blur);
    let soft = mix(0.16, 0.5, smoothstep(2.0, 9.0, eddy));
    let erode = mix(0.72, 0.06, n);
    let edge = near_edge(uv);
    return vec2f(extinction(w * (1.0 - edge), level, erode, soft), n);
}
