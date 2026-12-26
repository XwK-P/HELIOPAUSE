// How thick the steam is, down to its finest billows.
// The including shader declares `flow`, `cover`, `drift_a`, `drift_b` and `billows`.
//!include steam_grid

const THICKNESS: f32 = 300.0;   // extinction per share of steam, 1/m: fresh droplets of 3 to 4 micrometers
const THICKEST: f32 = 14.0;     // no steam hides more than this, 1/m
const DRY: f32 = 0.0020;        // steam this thin is dissolved by the air
const LOWEST_CUT: f32 = 0.16;   // how far crests stand out from the cloud, and
const DEEPEST_CUT: f32 = 0.86;  // how far clear air reaches into the creases
const TILE: f32 = 13.0;         // size of the noise tile, m
const FINE: f32 = 5.3;          // the second look at the tile is this much finer
const QUICK_LIFE: f32 = 0.36;   // seconds a billow lasts beside the bucket

// What the grids know of the steam at one place.
struct Steamy {
    share: f32,     // of source fluid; negative for cold vapor
    level: f32,     // what it reaches nearby
    fill: f32,      // how full of steam the surroundings are
    flow: vec3f,    // m/s
}

// Around the free jet and where it strikes, the water stays vapor and the fire is seen through it.
fn scorched(p: vec3f) -> f32 {
    let nearest = vec3f(steam.impact.x, clamp(p.y, steam.impact.y - 0.3, steam.nozzle.y + 0.5), steam.impact.z);
    let r = length(p - nearest) / 1.4;
    return min(steam.level, 1.0) * exp(-r * r * r * r);
}

// Extinction, 1/m. The cloud's surface lies where the mix of its own share and its surroundings' passes
// `cut`; `soft` is how gradually.
fn extinction(p: vec3f, s: Steamy, cut: f32, soft: f32) -> f32 {
    let ratio = min(abs(s.share) / (s.level + 1e-4), 1.0);
    let kept = smoothstep(cut, cut + soft, mix(ratio, s.fill, 0.55));
    let wet = THICKNESS * max(max(abs(s.share), 0.7 * s.level) - DRY, 0.0) * kept;
    let hot = 1.0 - 0.98 * smoothstep(0.25, 0.75, scorched(p) * (1.25 - cut));
    let cold = select(1.0, 0.2, s.share < 0.0);
    return wet * hot * cold / (1.0 + wet / THICKEST);
}

// Average over the billows, for light on the coarse grid.
fn mean_extinction(p: vec3f, s: Steamy) -> f32 { return extinction(p, s, 0.28, 0.45); }

// Nothing can be seen where even the highest crest does not reach.
fn is_empty(s: Steamy) -> bool {
    return s.level <= DRY || 0.45 * abs(s.share) / (s.level + 1e-4) + 0.55 * s.fill < LOWEST_CUT;
}

// Size of the largest billows at `p`: small near the source, tens of meters far away.
fn eddy_size(p: vec3f) -> f32 {
    return 0.8 + 0.16 * length(max(abs(p - steam.exit) - vec3f(2.0, 1.0, 1.0), vec3f(0.0)));
}

// One look at the tile where the air now at `p` was when the layer was laid down.
// x: how far above the average, y: how much lies in the largest billows.
fn billow_layer(q: vec3f, eddy: f32, blur: f32) -> f32 {
    let texels = f32(textureDimensions(billows).x) / TILE;
    let lump = TILE / 5.0;
    let sizes = lump * vec4f(1.0, 0.5, 0.25, 0.125);
    let coarse = textureSampleLevel(billows, linear_repeat, q / TILE, log2(max(blur * texels, 1.0)));
    // Lumps larger than the local eddies fade out. The smaller ones stand out by less, in step with their size.
    var a = pow(sizes / eddy, vec4f(SLOPE)) * smoothstep(vec4f(2.2 * eddy), vec4f(0.8 * eddy), sizes);
    a.w = 0.0;
    var sum = dot(coarse - MIDDLE, a);
    var total = dot(a, a);
    if blur < 0.4 {
        let turned = vec3f(q.x * 0.8 + q.z * 0.6, q.y, q.z * 0.8 - q.x * 0.6) + 3.1;
        let fine = textureSampleLevel(billows, linear_repeat, turned * FINE / TILE, log2(max(blur * FINE * texels, 1.0)));
        let small = sizes / FINE;
        let b = pow(small / eddy, vec4f(SLOPE)) * smoothstep(vec4f(2.2 * eddy), vec4f(0.8 * eddy), small);
        sum += dot(fine - MIDDLE, b);
        total += dot(b, b);
    }
    return sum / sqrt(total);
}
const SLOPE: f32 = 1.0;
const MIDDLE: f32 = 0.67;

struct Layers { age: vec2f, weight: vec2f }

fn quick_layers() -> Layers {
    let at = fract(steam.time / QUICK_LIFE + vec2f(0.0, 0.5));
    return Layers(at * QUICK_LIFE, 1.0 - abs(2.0 * at - 1.0));
}

fn quick_shift(k: f32) -> vec3f {
    return fract(floor(steam.time / QUICK_LIFE + 0.5 * k) * vec3f(0.7549, 0.5698, 0.6180) + 0.31 * k) * TILE;
}

// Beside the bucket the stream shears everything apart within a moment, so billows there live briefly.
// Farther off they are carried along for as long as they keep their shape.
fn billow(p: vec3f, uv: vec3f, v: vec3f, eddy: f32, blur: f32) -> f32 {
    let quick = smoothstep(17.0, 10.0, length(p - steam.exit));
    var sum = 0.0;
    var parts = 0.0;
    if quick > 0.0 {
        let l = quick_layers();
        for (var k = 0; k < 2; k++) {
            let w = l.weight[k] * quick;
            if w < 0.03 { continue; }
            sum += w * billow_layer(p - v * l.age[k] + quick_shift(f32(k)), eddy, blur);
            parts += w * w;
        }
    }
    if quick < 1.0 {
        let w = steam.layer_weight * (1.0 - quick);
        if w.x > 0.03 {
            sum += w.x * billow_layer(p - textureSampleLevel(drift_a, linear_clamp, uv, 0.0).xyz + steam.layer_shift[0].xyz, eddy, blur);
            parts += w.x * w.x;
        }
        if w.y > 0.03 {
            sum += w.y * billow_layer(p - textureSampleLevel(drift_b, linear_clamp, uv, 0.0).xyz + steam.layer_shift[1].xyz, eddy, blur);
            parts += w.y * w.y;
        }
    }
    return clamp(0.5 + sum / sqrt(max(parts, 1e-6)) * RELIEF, 0.0, 1.0);
}
const RELIEF: f32 = 1.5;

// Extinction with every billow, and in y how far under the crests the point lies (1 is a crest).
fn detailed(p: vec3f, uv: vec3f, s: Steamy, blur: f32) -> vec2f {
    let eddy = eddy_size(p);
    let n = billow(p, uv, s.flow, eddy, blur);
    let soft = mix(0.07, 0.25, smoothstep(3.0, 12.0, eddy));
    let edge = 1.0 - near_edge(uv);
    return vec2f(extinction(p, Steamy(s.share * edge, s.level, s.fill * edge, s.flow), mix(DEEPEST_CUT, LOWEST_CUT, n), soft), n);
}

fn steam_at(uv: vec3f) -> Steamy {
    let around = textureSampleLevel(cover, linear_clamp, uv, 0.0);
    let here = textureSampleLevel(flow, linear_clamp, uv, 0.0);
    return Steamy(here.w, around.x, around.z, here.xyz);
}
