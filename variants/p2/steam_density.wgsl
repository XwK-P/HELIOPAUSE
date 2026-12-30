// How thick the steam is, down to its finest billows.
// The including shader declares `flow`, `cover`, `inward`, `drift_a`, `drift_b` and `billows`.
//!include steam_grid

// Billows with their finest folds, torn rims and deeper shade, for the fastest graphics cards.
override FINEST: bool = false;
// A shadow from farther off shows neither bends nor folds, so it is looked for without them.
var<private> plain: bool = false;
// Where the picture's ray goes, and how much of the cloud's rim the last place showed.
var<private> gaze: vec3f;
var<private> at_rim: f32;
// How far the finest billows alone stand out: in the last look at `billow_layer`, and in `billow`.
var<private> fray: f32;
var<private> frayed: f32;

const THICKNESS: f32 = 300.0;   // extinction per share of steam, 1/m: fresh droplets of 3 to 4 micrometers
const THICKEST: f32 = 14.0;     // no steam hides more than this, 1/m
const DRY: f32 = 0.0040;        // the air dissolves steam this thin, and sooner in the creases
const LOWEST_CUT: f32 = 0.16;   // how far crests stand out from the cloud, and
const DEEPEST_CUT: f32 = 0.86;  // how far clear air reaches into the creases
const TILE: f32 = 13.0;         // size of the noise tile, m
const FINE: f32 = 5.3;          // the second look at the tile is this much finer,
const LARGE: f32 = 2.9;         // and a third, where the billows outgrow the tile's, this much coarser
const QUICK_LIFE: f32 = 0.22;   // seconds a billow lasts beside the bucket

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

// How much the smooth map of the surroundings counts against the flow's own cells. Beside the bucket the steam
// ends within one cell, whose layers would show.
fn evenness(p: vec3f) -> f32 { return mix(0.72, 0.55, smoothstep(3.0, 16.0, length(p - steam.exit))); }

// How much of the place is steam: 1 deep in the cloud, 0 far outside. Its surface lies where this passes a cut
// that differs between crests and creases.
fn fullness(p: vec3f, s: Steamy) -> f32 { return mix(min(abs(s.share) / (s.level + 1e-4), 1.0), s.fill, evenness(p)); }

// Extinction, 1/m, where the cloud is cut `depth` under its surface; `soft` is how gradually it begins.
fn extinction(p: vec3f, s: Steamy, depth: f32, cut: f32, soft: f32) -> f32 {
    let kept = smoothstep(0.0, soft, depth);
    let most = max(abs(s.share), 0.7 * s.level);
    let dry = DRY * (1.0 + 3.0 * (cut - LOWEST_CUT));
    let wet = THICKNESS * most * smoothstep(dry, 1.6 * dry, most) * kept;
    let hot = 1.0 - 0.98 * smoothstep(0.25, 0.75, scorched(p) * (1.25 - cut));
    // Fades in, or traces of vapor in the hot cloud would cut it into the layers of the grid.
    let cold = 1.0 - 0.8 * smoothstep(0.0, 0.5, -s.share / (s.level + 1e-4));
    return wet * hot * cold / (1.0 + wet / THICKEST);
}

// Average over the billows, for light on the coarse grid.
fn mean_extinction(p: vec3f, s: Steamy) -> f32 { return extinction(p, s, fullness(p, s) - 0.28, 0.28, 0.45); }

// Size of the largest billows at `p`: small near the source, tens of meters far away.
fn eddy_size(p: vec3f) -> f32 {
    return 0.8 + 0.16 * length(max(abs(p - steam.exit) - vec3f(2.0, 1.0, 1.0), vec3f(0.0)));
}

// Eddies wind the billows up: each place is looked up a little aside, by a vector that turns within a billow's size. It
// belongs to the layer, and so it goes with the air. The looks keep their scale and `eddy` only weighs them, or the
// pattern would swim where the billows grow.
fn bent(q: vec3f, eddy: f32, blur: f32) -> vec3f {
    let at = q / (2.0 * TILE);
    let level = log2(max(blur / (2.0 * TILE) * f32(textureDimensions(billows).x), 1.0));
    let turn = textureSampleLevel(billows, linear_repeat, at, level) - MIDDLE;
    let sizes = 0.4 * TILE * vec4f(1.0, 0.5, 0.25, 0.125);
    let far = sizes * sqrt(sizes / min(eddy, 0.4 * TILE)) * smoothstep(vec4f(1.8 * eddy), vec4f(0.6 * eddy), sizes);
    // Each size of eddy pushes along a direction of its own.
    let push = far * turn;
    return BEND * (push.x * vec3f(1.0, 1.0, 1.0) + push.y * vec3f(1.0, -1.0, -1.0) + push.z * vec3f(-1.0, 1.0, -1.0) + push.w * vec3f(-1.0, -1.0, 1.0));
}
const BEND: f32 = 0.6;          // tuned by judgment to the test stand in the photographs of docs/direction/references

// How far the billows stand out from the average at `place`, which is where the air was when the layer was laid down.
fn billow_layer(place: vec3f, eddy: f32, blur: f32) -> f32 {
    fray = 0.0;
    var bend = vec3f(0.0);
    if FINEST && !plain { bend = bent(place, eddy, blur); }
    // The large billows bend less, and the finer ones on them more.
    let q = place + 0.3 * bend;
    let texels = f32(textureDimensions(billows).x) / TILE;
    let lump = TILE / 5.0;
    let sizes = lump * vec4f(1.0, 0.5, 0.25, 0.125);
    let coarse = textureSampleLevel(billows, linear_repeat, q / TILE, log2(max(blur * texels, 1.0)));
    // Lumps larger than the local eddies fade out. The smaller ones stand out by less, in step with their size.
    var a = pow(sizes / eddy, vec4f(SLOPE)) * smoothstep(vec4f(2.2 * eddy), vec4f(0.8 * eddy), sizes);
    a.w = 0.0;
    var sum = dot(coarse - MIDDLE, a);
    var total = dot(a, a);
    if eddy > 2.0 {
        let turned = vec3f(q.x * 0.8 - q.z * 0.6, q.y, q.z * 0.8 + q.x * 0.6) + 5.7;
        let large = textureSampleLevel(billows, linear_repeat, turned / (LARGE * TILE), log2(max(blur * texels / LARGE, 1.0)));
        let big = sizes * LARGE;
        // Fades in from nothing, or its start would show as a seam through the cloud.
        let c = smoothstep(2.0, 4.0, eddy) * pow(big / eddy, vec4f(SLOPE)) * smoothstep(vec4f(2.2 * eddy), vec4f(0.8 * eddy), big);
        sum += dot(large - MIDDLE, c);
        total += dot(c, c);
    }
    // Large billows keep a smooth face, and tear at their rims.
    var torn = 1.0;
    if FINEST { torn = mix(1.0, 0.45, smoothstep(-0.2, 0.7, sum / sqrt(total))); }
    if blur < 0.4 {
        let r = place + 0.6 * bend;
        let turned = vec3f(r.x * 0.8 + r.z * 0.6, r.y, r.z * 0.8 - r.x * 0.6) + 3.1;
        let fine = textureSampleLevel(billows, linear_repeat, turned * FINE / TILE, log2(max(blur * FINE * texels, 1.0)));
        let small = sizes / FINE;
        let b = pow(small / eddy, vec4f(SLOPE)) * smoothstep(vec4f(2.2 * eddy), vec4f(0.8 * eddy), small);
        sum += torn * dot(fine - MIDDLE, b);
        total += dot(b, b);
        if FINEST { fray = dot(fine - MIDDLE, b) / length(b); }
    }
    if FINEST && blur < 0.08 {
        let r = place + 0.9 * bend;
        let turned = vec3f(r.y, r.x * 0.6 + r.z * 0.8, r.z * 0.6 - r.x * 0.8) + 9.7;
        let folds = textureSampleLevel(billows, linear_repeat, turned * FINE * FINE / TILE, log2(max(blur * FINE * FINE * texels, 1.0)));
        let b = pow(sizes / (FINE * FINE) / eddy, vec4f(SLOPE));
        sum += torn * dot(folds - MIDDLE, b);
        total += dot(b, b);
        fray = 0.8 * fray + 0.6 * dot(folds - MIDDLE, b) / length(b);
    }
    return sum / sqrt(total);
}
const SLOPE: f32 = 1.0;
const MIDDLE: f32 = 0.67;

struct Layers { age: vec2f, weight: vec2f }

fn quick_layers() -> Layers {
    let at = fract((steam.time + steam.since) / QUICK_LIFE + vec2f(0.0, 0.5));
    return Layers(at * QUICK_LIFE, 1.0 - abs(2.0 * at - 1.0));
}

fn quick_shift(k: f32) -> vec3f {
    return fract(floor((steam.time + steam.since) / QUICK_LIFE + 0.5 * k) * vec3f(0.7549, 0.5698, 0.6180) + 0.31 * k) * TILE;
}

fn quickness(p: vec3f) -> f32 { return smoothstep(17.0, 10.0, length(p - steam.exit)); }

// How fast billows move in air that moves at `v`. Beside the bucket they keep to the stream as a whole:
// carried by every layer of it at its own speed they would be drawn out to threads.
fn billow_speed(p: vec3f, v: vec3f) -> vec3f {
    let stream = vec3f(30.0 * sqrt(min(steam.level, 1.0)) * exp(-max(p.x - steam.exit.x, 0.0) / 25.0), 0.0, 0.0);
    return mix(v, stream, quickness(p) * min(steam.level, 1.0));
}

// Beside the bucket the stream shears everything apart within a moment, so billows there live briefly.
// Farther off they are carried along for as long as they keep their shape, and where the flow has torn
// them (w of the drift), brief ones take their place. `now` is the place itself, and `p` where its air was at the last step.
fn billow(now: vec3f, p: vec3f, uv: vec3f, v: vec3f, eddy: f32, blur: f32) -> f32 {
    var quick = quickness(p);
    var a = vec4f(0.0);
    var b = vec4f(0.0);
    // One layer takes over from the other within half the time. Until then only one has to be looked up.
    let one = smoothstep(0.25, 0.75, steam.layer_weight.x);
    var slow = vec2f(one, 1.0 - one) * (1.0 - quick);
    if quick < 1.0 {
        if one > 0.0 { a = textureSampleLevel(drift_a, linear_clamp, uv, 0.0); }
        if one < 1.0 { b = textureSampleLevel(drift_b, linear_clamp, uv, 0.0); }
        let torn = slow * vec2f(a.w, b.w);
        slow -= torn;
        quick += torn.x + torn.y;
    }
    var sum = 0.0;
    var parts = 0.0;
    frayed = 0.0;
    if quick > 0.0 {
        let l = quick_layers();
        let along = billow_speed(p, v);
        for (var k = 0; k < 2; k++) {
            let w = l.weight[k] * quick;
            if w < 0.03 { continue; }
            sum += w * billow_layer(now - along * l.age[k] + quick_shift(f32(k)), eddy, blur);
            parts += w * w;
            frayed += w * fray;
        }
    }
    if slow.x > 0.03 {
        sum += slow.x * billow_layer(p - a.xyz + steam.layer_shift[0].xyz, eddy, blur);
        parts += slow.x * slow.x;
        frayed += slow.x * fray;
    }
    if slow.y > 0.03 {
        sum += slow.y * billow_layer(p - b.xyz + steam.layer_shift[1].xyz, eddy, blur);
        parts += slow.y * slow.y;
        frayed += slow.y * fray;
    }
    frayed /= sqrt(max(parts, 1e-6));
    return clamp(0.5 + sum / sqrt(max(parts, 1e-6)) * RELIEF, 0.0, 1.0);
}
const RELIEF: f32 = 1.5;
const BULGE: f32 = 0.7;         // height of a billow over its crease, in sizes of the largest billows

// Where the flow ends within a cell or two, its surface is smooth, whatever `cut` says. There a billow is looked up
// nearer to the cloud's middle and a crease farther out, which moves the surface itself: this much from the lowest
// crease to the highest crest.
fn bulge(p: vec3f, uv: vec3f, eddy: f32) -> vec3f {
    return textureSampleLevel(inward, linear_clamp, uv, 0.0).xyz * (BULGE * min(eddy, 5.0) * (1.0 - quickness(p)));
}

// The top of the cloud dissolves at a height that differs from place to place, or it would end in a flat lid.
fn sagging(p: vec3f, uv: vec3f) -> f32 {
    if uv.y < 0.7 { return 0.0; }
    let lump = textureSampleLevel(billows, linear_repeat, (p - vec3f(0.0, 4.0 * steam.time, 0.0)) / 90.0, 2.0).x;
    return 0.35 * (lump - MIDDLE);
}

// Where a view ray grazes the cloud, it shows the cloud's rim: 1 there, and 0 where it strikes a face.
fn grazing(uv: vec3f) -> f32 {
    let into = textureSampleLevel(inward, linear_clamp, uv, 0.0).xyz;
    let steep = length(into);
    return smoothstep(0.0, 0.3, steep) * (1.0 - smoothstep(0.25, 0.6, abs(dot(gaze, into)) / max(steep, 0.01)));
}

// Extinction, 1/m, at a rim. Thin steam dries up first, so a rim is torn where the finest billows stir it, fades over a few
// tenths of a meter and leaves shreds in the clear air around it.
fn torn_rim(p: vec3f, s: Steamy, depth: f32, cut: f32, soft: f32, rim: f32) -> f32 {
    let thick = extinction(p, s, depth, cut, soft) * mix(1.0, smoothstep(0.0, 0.2, depth), rim);
    if depth <= -SHREDS_REACH || thick >= SHREDS { return thick; }
    let out = clamp(0.5 - 1.5 * frayed, 0.0, 1.0) + min(depth, 0.0) / SHREDS_REACH;
    // Neither beside the bucket nor at the fire, and none where there is hardly any steam nearby.
    let left = smoothstep(3.0, 8.0, length(p - steam.exit)) * (1.0 - scorched(p)) * smoothstep(1.0, 3.0, s.level / DRY) * smoothstep(0.04, 0.12, depth + cut);
    return max(thick, SHREDS * rim * smoothstep(0.0, 0.6, out) * left);
}
// Tuned by judgment to the rims in the photographs of docs/direction/references.
const TEAR: f32 = 0.6;          // how deep the finest billows tear a rim,
const SHREDS: f32 = 1.5;        // how much the shreds hide, 1/m,
const SHREDS_REACH: f32 = 0.14; // and how far out they are found, in shares of fullness

// The steam at one place with every billow.
struct Look {
    thick: f32,     // extinction, 1/m
    crest: f32,     // 1 on a crest, 0 in a crease
    depth: f32,     // how far under the cloud's surface, in shares of fullness; negative outside
}

// Where the cloud ends more than `clear` below what even the highest crest reaches, no billow is looked for.
fn detailed(now: vec3f, uv_now: vec3f, blur: f32, clear: f32) -> Look {
    var p = now;
    var uv = uv_now;
    if steam.since > 0.0 {
        // The cloud took no step for this picture, so its air is carried on from where the last one left it. Beside the
        // bucket the stream stays where it is, and only its billows move.
        p -= steam.since * (1.0 - quickness(now)) * textureSampleLevel(flow, linear_clamp, uv_now, 0.0).xyz;
        uv = grid_uv(p);
    }
    let eddy = eddy_size(p);
    let bulge = bulge(p, uv, eddy);
    let most = steam_at(grid_uv(p + 0.5 * bulge));
    let highest = fullness(p, most) - LOWEST_CUT;
    var rim = 0.0;
    if FINEST && !plain { rim = grazing(uv); }
    at_rim = rim;
    if most.level <= DRY || highest < -select(clear, max(clear, SHREDS_REACH), rim > 0.0) { return Look(0.0, 0.0, min(highest, 0.0) - 0.5); }
    let n = billow(now, p, uv, most.flow, eddy, blur * 1.6);
    var soft = mix(0.12, 0.25, smoothstep(3.0, 12.0, eddy));
    if FINEST { soft *= 0.5; }
    // The stream is whole where it leaves the bucket, and folds air in on its way.
    let deepest = mix(0.40, DEEPEST_CUT, smoothstep(1.0, 12.0, length(p - steam.exit)));
    let edge = 1.0 - near_edge(uv + vec3f(0.0, sagging(p, uv), 0.0));
    let near = steam_at(grid_uv(p + (n - 0.5) * bulge));
    let b = Steamy(near.share * edge, near.level, near.fill * edge, near.flow);
    let cut = mix(deepest, LOWEST_CUT, n);
    let depth = fullness(p, b) - cut;
    if rim > 0.0 {
        let torn = depth - TEAR * rim * abs(frayed);
        return Look(torn_rim(p, b, torn, cut, soft, rim), n, torn);
    }
    return Look(extinction(p, b, depth, cut, soft), n, depth);
}

fn steam_at(uv: vec3f) -> Steamy {
    let here = textureSampleLevel(flow, linear_clamp, uv, 0.0);
    let around = textureSampleLevel(cover, linear_clamp, uv, 0.0);
    return Steamy(here.w, around.x, around.z, here.xyz);
}
