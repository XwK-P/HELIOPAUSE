// How thick the steam is, down to its finest billows.
// The including shader declares `flow`, `cover`, `drift_a`, `drift_b` and `billows`.
//!include steam_grid

const THICKNESS: f32 = 40.0;    // extinction of undiluted steam, 1/m
const DRY: f32 = 0.0035;        // steam this thin is dissolved by the air
const LOWEST_CUT: f32 = 0.16;
const TILE: f32 = 13.0;         // size of the noise tile, m
const FINE: f32 = 5.3;          // the second look at the tile is this much finer

// What the grids know of the steam at one place.
struct Steamy {
    share: f32,     // of source fluid; negative for cold vapor
    level: f32,     // what it reaches nearby
    fill: f32,      // how full of steam the surroundings are
}

// Near the free jet and the sheet of flame in the trench the water stays vapor, and the fire is seen through it.
fn scorched(p: vec3f) -> f32 {
    let past = p.x - steam.exit.x;
    let q = vec2f((p.y - steam.exit.y - 0.3 - 0.08 * max(past, 0.0)) / (1.5 + 0.06 * max(past, 0.0)), p.z / 3.4);
    let sheet = exp(-dot(q, q) * dot(q, q)) * smoothstep(-2.6, -1.0, past) * smoothstep(9.0, 3.0, past);
    let r = length(p.xz - steam.nozzle.xz) / 1.5;
    let jet = exp(-r * r * r * r) * smoothstep(1.0, 2.0, p.y) * smoothstep(steam.nozzle.y + 1.5, steam.nozzle.y, p.y);
    return min(steam.level, 1.0) * max(sheet, jet);
}

// Extinction, 1/m. The cloud's surface lies where the mix of its own share and its surroundings' passes
// `cut`; `soft` is how gradually.
fn extinction(p: vec3f, s: Steamy, cut: f32, soft: f32) -> f32 {
    let ratio = min(abs(s.share) / (s.level + 1e-4), 1.0);
    let kept = smoothstep(cut, cut + soft, mix(ratio, s.fill, 0.55));
    let wet = max(mix(abs(s.share), s.level, 0.35) - DRY, 0.0) * kept;
    // Undiluted exhaust is too hot for droplets, so the core of the stream is clear.
    let hot = 1.0 - 0.98 * max(smoothstep(0.28, 0.55, s.share), smoothstep(0.25, 0.75, scorched(p) * (1.25 - cut)));
    let cold = select(1.0, 0.15, s.share < 0.0);
    return THICKNESS * wet * hot * cold / (1.0 + 3.0 * wet);
}

// Average over the billows, for light on the coarse grid.
fn mean_extinction(p: vec3f, s: Steamy) -> f32 { return extinction(p, s, 0.28, 0.45); }

// Nothing can be seen where even the highest crest does not reach.
fn is_empty(s: Steamy) -> bool {
    return s.level <= DRY || 0.45 * abs(s.share) / (s.level + 1e-4) + 0.55 * s.fill < LOWEST_CUT;
}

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
fn detailed(p: vec3f, uv: vec3f, s: Steamy, blur: f32) -> vec2f {
    let eddy = eddy_size(p);
    let n = billow(p, uv, eddy, blur);
    let soft = mix(0.10, 0.4, smoothstep(3.0, 9.0, eddy));
    let edge = 1.0 - near_edge(uv);
    return vec2f(extinction(p, Steamy(s.share * edge, s.level, s.fill * edge), mix(0.88, LOWEST_CUT, n), soft), n);
}

fn steam_at(uv: vec3f) -> Steamy {
    let around = textureSampleLevel(cover, linear_clamp, uv, 0.0);
    return Steamy(textureSampleLevel(flow, linear_clamp, uv, 0.0).w, around.x, around.z);
}
