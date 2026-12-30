// Moves the steam by one step: carry, push, make it free of divergence.
// `flow` holds velocity in xyz (m/s) and steam in w: the share of source fluid in the air.
// Negative w is cold oxygen vapor, which sinks. Both are carried the same way.
//!include steam_grid
//!include steam_gates
//!include noise

@group(0) @binding(0) var<uniform> steam: Steam;
@group(0) @binding(1) var linear_clamp: sampler;
@group(0) @binding(2) var<storage, read> axes: array<vec4f>;   // center, width, coupling to the cell before, after
@group(0) @binding(3) var<storage, read> gates: array<u32>;
@group(1) @binding(0) var flow: texture_3d<f32>;
@group(1) @binding(1) var ahead: texture_3d<f32>;
@group(1) @binding(2) var spin: texture_3d<f32>;
@group(1) @binding(3) var<storage, read> pressure: array<f32>;
@group(1) @binding(4) var out_flow: texture_storage_3d<rgba16float, write>;
@group(1) @binding(5) var<storage, read_write> source: array<f32>;

const RISE: f32 = 55.0;         // upward pull on thin steam per share of it, m/s2: warm, and warmed by its own condensing
const MOST_RISE: f32 = 10.0;     // no gas falls upward faster than gravity pulls the air around it down
const CURL: f32 = 0.07;         // vorticity confinement
const TOP_SPEED: f32 = 55.0;
const JET_SPEED: f32 = 42.0;
const STREAM: f32 = 25.0;       // length of the stream that the exhaust pushes along, m
const FOLDING: f32 = 0.7;
const THINNING: f32 = 0.35;     // steam lost to the air it takes in, so that folding spreads it and makes none
const BLOCK: f32 = 1.6;         // length of the region that throws the steam, m

struct Cell { center: vec3f, size: vec3f }

fn cell(id: vec3u) -> Cell {
    let n = vec3u(steam.flow_cells);
    let x = axes[id.x];
    let y = axes[n.x + id.y];
    let z = axes[n.x + n.y + id.z];
    return Cell(vec3f(x.x, y.x, z.x), vec3f(x.y, y.y, z.y));
}

fn still_air(p: vec3f) -> vec4f { return vec4f(wind_at(p.y), 0.0); }

fn sample_flow(t: texture_3d<f32>, p: vec3f) -> vec4f {
    let uv = grid_uv(p);
    if uv.x < 0.0 || uv.x > 1.0 || uv.z < 0.0 || uv.z > 1.0 || uv.y > 1.0 { return still_air(p); }
    return textureSampleLevel(t, linear_clamp, uv, 0.0);
}

fn departure(p: vec3f, v: vec3f) -> vec3f {
    let middle = sample_flow(flow, p - 0.5 * steam.dt * v).xyz;
    return p - steam.dt * middle;
}

@compute @workgroup_size(4, 4, 4)
fn advect(@builtin(global_invocation_id) id: vec3u) {
    if any(id >= vec3u(steam.flow_cells)) { return; }
    let p = cell(id).center;
    if steam.tick < 0.5 { textureStore(out_flow, id, still_air(p)); return; }
    let v = textureLoad(flow, id, 0).xyz;
    textureStore(out_flow, id, sample_flow(flow, departure(p, v)));
}

// How fast folds finer than the grid carry steam into the air next to it, 1/s. Least beside the stand,
// where the stream is still too fast to spread. It ends with the firing, or the cloud would go on growing.
fn folding(p: vec3f) -> f32 { return FOLDING * min(steam.level, 1.0) * smoothstep(10.0, 32.0, p.x); }

// Sharpens the carried value with what the trip back shows was lost, within the range it came from.
fn corrected(id: vec3u, p: vec3f, now: vec4f, moved: vec4f) -> vec4f {
    let back = sample_flow(ahead, p + steam.dt * moved.xyz);
    let start_at = grid_uv(departure(p, now.xyz));
    if any(start_at < vec3f(0.0)) || any(start_at > vec3f(1.0)) { return moved; }
    let base = vec3i(floor(start_at * steam.flow_cells - 0.5));
    let last = vec3i(steam.flow_cells) - 1;
    var low = vec4f(1e9);
    var high = vec4f(-1e9);
    for (var i = 0; i < 8; i++) {
        let c = textureLoad(flow, clamp(base + vec3i(i & 1, (i >> 1) & 1, i >> 2), vec3i(0), last), 0);
        low = min(low, c);
        high = max(high, c);
    }
    // The velocity gets less of it: fully sharpened, neighboring cells start to jitter against each other.
    let f = clamp(moved + vec4f(0.25, 0.25, 0.25, 0.5) * (now - back), low, high);
    return vec4f(f.xyz, mix(f.w, max(high.w, f.w), min(steam.dt * folding(p), 0.5)));
}

// Keeps small eddies turning that the grid would otherwise smear out.
fn confinement(id: vec3u, size: vec3f) -> vec3f {
    let at = vec3i(id);
    let last = vec3i(steam.flow_cells) - 1;
    let w = textureLoad(spin, at, 0);
    let g = vec3f(
        textureLoad(spin, min(at + vec3i(1, 0, 0), last), 0).w - textureLoad(spin, max(at - vec3i(1, 0, 0), vec3i(0)), 0).w,
        textureLoad(spin, min(at + vec3i(0, 1, 0), last), 0).w - textureLoad(spin, max(at - vec3i(0, 1, 0), vec3i(0)), 0).w,
        textureLoad(spin, min(at + vec3i(0, 0, 1), last), 0).w - textureLoad(spin, max(at - vec3i(0, 0, 1), vec3i(0)), 0).w) / size;
    let n = g / (length(g) + 1e-4);
    let h = min(size.x, min(size.y, size.z)) * 1.4;
    let push = cross(n, w.xyz) * CURL * h * min(w.w, 25.0) / (w.w + 1e-3);
    return push * w.w / (1.0 + 0.02 * w.w);
}

// Whether the exhaust has come this far from the bucket since the engine started.
fn arrived(past: f32) -> f32 { return smoothstep(steam.reach, 0.8 * steam.reach - 1.0, past); }

struct Source { weight: f32, flow: vec4f }

// The mixture of exhaust and flash-boiled water leaving the bucket along +x.
fn thrown(p: vec3f) -> Source {
    if steam.level <= 0.001 { return Source(0.0, vec4f(0.0)); }
    let along = p.x - steam.exit.x + 0.6;
    let across = vec2f(p.z / (steam.exit_half.x + 0.5), (p.y - steam.exit.y) / (steam.exit_half.y + 0.2));
    let r = length(across);
    let inside = smoothstep(1.15, 0.8, r) * smoothstep(-0.1, 0.2, along) * smoothstep(BLOCK + 0.3, BLOCK, along);
    if inside <= 0.0 { return Source(0.0, vec4f(0.0)); }
    let t = steam.time;
    let gust = vec3f(noise3(vec3f(p.yz * 0.9, t * 9.0)), noise3(vec3f(p.zy * 0.9 + 31.0, t * 8.0)), noise3(vec3f(p.yz * 0.9 - 17.0, t * 8.0))) - 0.5;
    let speed = JET_SPEED * sqrt(steam.level);
    let v = speed * vec3f(1.0 + 0.5 * gust.x, 0.10 + 0.5 * gust.y, 0.8 * gust.z);
    let wet = clamp(steam.deluge, 0.15, 1.2);
    return Source(inside, vec4f(v, (0.55 + 0.65 * smoothstep(0.7, 0.1, r)) * wet * (0.8 + 0.5 * gust.x)));
}

// The exhaust leaves the bucket at 350 m/s, more than the grid can carry. What it would push along on
// its way is pushed here instead, over a stream that widens as a jet does.
fn stream_push(p: vec3f, v: vec3f) -> vec3f {
    if steam.level <= 0.001 { return vec3f(0.0); }
    let past = p.x - steam.exit.x;
    // Air all around is drawn along with it, which keeps the stand clear.
    let near = exp(-max(p.y, 0.0) / 16.0 - p.z * p.z / 90.0) * smoothstep(-8.0, 0.0, p.x) * smoothstep(18.0, 6.0, p.x);
    let drawn = vec3f(6.0 * near * steam.level * smoothstep(6.0, 1.5, v.x), 0.0, 0.0);
    if past < 0.0 || past > STREAM { return drawn; }
    let along = past / STREAM;
    let q = vec2f(p.z, p.y - 1.0 - 0.06 * past) / (1.6 + 0.12 * past);
    let goal = JET_SPEED * sqrt(steam.level) * (1.0 - 0.5 * along);
    return drawn + vec3f(max(goal - v.x, 0.0) * exp(-2.0 * dot(q, q)) * 4.0 * (1.0 - along) * arrived(past), 0.0, 0.0);
}

// How fast the air expands where steam heats it, 1/s.
fn swelling(w: f32) -> f32 { return 0.25 * smoothstep(0.008, 0.12, w); }

fn shake(q: vec3f) -> vec3f {
    return vec3f(noise3(q), noise3(q.yzx + 19.0), noise3(q.zxy - 23.0)) - 0.5;
}

// Eddies between the size of a cell and the size of the stream, which start the billows rolling.
// They travel with the stream and grow with the distance from the bucket.
fn eddies(p: vec3f, w: f32) -> vec3f {
    let away = max(p.x - steam.exit.x, 0.0);
    let present = smoothstep(0.004, 0.05, w) * sqrt(min(steam.level, 1.0));
    if present <= 0.0 || away > 110.0 { return vec3f(0.0); }
    let t = steam.time;
    // Beyond 45 m less than half a meter per second squared is left of the first.
    var near = vec3f(0.0);
    if away < 45.0 { near = shake((p - vec3f(13.0 * t, 1.5 * t, 0.0)) / 1.3) * 70.0 * exp(-away / 9.0); }
    let far = shake((p - vec3f(5.0 * t, 2.0 * t, 0.0)) / 5.0) * 55.0 * exp(-away / 35.0);
    return (near + far) * present;
}

// Steam gained per second from the water in the trench and from spray over the wet ground.
fn boil(p: vec3f) -> vec4f {
    if steam.level <= 0.001 || steam.deluge <= 0.0 { return vec4f(0.0); }
    if p.x < 4.0 || p.x > 40.0 || p.y > 6.0 || abs(p.z) > 14.0 { return vec4f(0.0); }
    let bubble = noise3(vec3f(p * 0.8) + vec3f(0.0, -steam.time * 2.0, 0.0));
    // Water in the trench flashes along its whole length, once the exhaust is there.
    let q = vec2f(p.z / 3.2, (p.y - 1.0) / 2.0);
    let trench = exp(-dot(q, q)) * smoothstep(12.0, 20.0, p.x) * smoothstep(36.0, 24.0, p.x) * smoothstep(0.35, 0.7, bubble);
    let aside = p.z / 6.0;
    let spray = exp(-p.y * 2.2) * exp(-aside * aside) * smoothstep(4.0, 9.0, p.x) * smoothstep(40.0, 14.0, p.x)
        * smoothstep(0.42, 0.7, noise3(vec3f(p.xz * 0.35, steam.time * 0.5)));
    let strength = min(steam.deluge, 1.2) * sqrt(steam.level) * arrived(p.x - steam.exit.x);
    return vec4f(0.0, trench * 14.0, 0.0, trench * 1.6 + spray * 0.05) * strength;
}

// Cold vapor falling from the tank's vent and, before ignition, from the nozzle.
fn cold(p: vec3f) -> Source {
    let h = flow_cell_size(p);
    let a = p - steam.vent_place - vec3f(0.0, 0.25, 0.0);
    let vent_size = max(vec3f(0.35), h * 0.9);
    let vent = exp(-dot(a / vent_size, a / vent_size)) * steam.vent;
    let b = p - steam.nozzle + vec3f(0.0, 0.3, 0.0);
    let drip_size = max(vec3f(steam.nozzle_radius), h * 0.8);
    let drip = exp(-dot(b / drip_size, b / drip_size)) * steam.chill * (1.0 - smoothstep(0.02, 0.1, steam.level));
    let pulse = 0.7 + 0.6 * noise3(vec3f(steam.time * 2.3, 0.5, 0.5));
    return Source(clamp(vent + drip, 0.0, 1.0), vec4f(vent * 1.2 * pulse, 0.6 * vent - 2.5 * drip, vent * 0.9, -0.10 * pulse));
}

// The turbine's exhaust blows down from its pipe and turns white a few pipe widths below it.
fn turbine_jet(p: vec3f) -> Source {
    let size = max(vec3f(0.3), flow_cell_size(p) * 0.9);
    let d = (p - steam.turbine.xyz + vec3f(0.0, 0.5, 0.0)) / size;
    return Source(exp(-dot(d, d)) * smoothstep(0.02, 0.2, steam.turbine.w), vec4f(0.0, -12.0, 0.0, 0.28 * steam.turbine.w));
}

// Before ignition the deflector's water stands around it as a mist that sinks.
fn mist(p: vec3f) -> Source {
    let d = (p - steam.impact + vec3f(0.0, 0.3, 0.0)) / vec3f(1.6, 0.9, 1.6);
    let ragged = smoothstep(0.3, 0.7, noise3(vec3f(p * 1.4) - vec3f(0.0, steam.time * 3.0, 0.0)));
    let weight = exp(-dot(d, d)) * ragged * clamp(steam.deluge, 0.0, 1.0) * (1.0 - smoothstep(0.02, 0.1, steam.level));
    return Source(weight, vec4f(d.x * 2.0, 1.0, d.z * 2.0, -0.014));
}

// The real exhaust crosses the first tens of meters too fast to rise on the way; ours is slower,
// so its pull upward is held back by as much.
fn lift(p: vec3f, w: f32) -> f32 {
    let pull = RISE * w / (1.0 + RISE / MOST_RISE * abs(w));
    let held = mix(1.0, smoothstep(6.0, 18.0, p.x - steam.exit.x), min(steam.level, 1.0));
    return pull * select(1.0, held, w > 0.0);
}

fn blend(f: vec4f, s: Source) -> vec4f {
    return mix(f, vec4f(f.xyz + s.flow.xyz * steam.dt * 8.0, s.flow.w), s.weight * min(steam.dt * 12.0, 1.0));
}

@compute @workgroup_size(4, 4, 4)
fn push(@builtin(global_invocation_id) id: vec3u) {
    if any(id >= vec3u(steam.flow_cells)) { return; }
    let c = cell(id);
    let p = c.center;
    if walls(id, c).solid { textureStore(out_flow, id, vec4f(0.0)); return; }
    let now = textureLoad(flow, id, 0);
    var f = textureLoad(ahead, id, 0);
    // In clear air that moves evenly there is next to nothing to sharpen and nothing to see, and that is most of the box.
    let steamy = now.w != 0.0 || f.w != 0.0;
    if steamy || distance(now.xyz, f.xyz) > 0.4 { f = corrected(id, p, now, f); }
    let dt = steam.dt;

    var push = vec3f(0.0, lift(p, f.w), 0.0) + stream_push(p, f.xyz);
    if steamy { push += confinement(id, c.size) + eddies(p, f.w); }
    let rough = exp(-p.y * 1.5) * 0.8;
    f = vec4f(f.xyz + dt * push, f.w);
    f = vec4f(f.xyz * vec3f(1.0 - dt * rough, 1.0, 1.0 - dt * rough), f.w);

    let gain = boil(p);
    f = vec4f(f.xyz + dt * gain.xyz, min(f.w + dt * gain.w, max(f.w, 0.9)));
    let jet = thrown(p);
    f = mix(f, jet.flow, jet.weight);
    if p.x < 8.0 && p.y < 20.0 { f = blend(blend(blend(f, cold(p)), mist(p)), turbine_jet(p)); }

    // Mixing with dry air takes the thinnest steam first.
    f.w = sign(f.w) * max(abs(f.w) * (1.0 - dt * (0.012 + swelling(f.w) + THINNING * folding(p))) - dt * 0.0009, 0.0);
    let edge = near_edge(grid_uv(p));
    f = mix(f, still_air(p), min(edge * edge * dt * 3.0, 1.0));
    let speed = length(f.xyz);
    f = vec4f(f.xyz * min(1.0, TOP_SPEED / max(speed, 1e-3)), f.w);
    textureStore(out_flow, id, f);
}

fn walls(id: vec3u, c: Cell) -> Faces {
    let ground = vec3f(1.0, f32(id.y > 0u), 1.0);
    if !near_solids(c.center, c.size) { return Faces(ground, vec3f(1.0), false); }
    let n = vec3u(steam.flow_cells);
    return faces(id.x + n.x * (id.y + n.y * id.z), n.x, n.x * n.y);
}

// Divergence for the pressure solver, and the spin that `push` feeds next time.
@compute @workgroup_size(4, 4, 4)
fn measure(@builtin(global_invocation_id) id: vec3u) {
    let n = vec3u(steam.flow_cells);
    if any(id >= n) { return; }
    let c = cell(id);
    let at = vec3i(id);
    let last = vec3i(n) - 1;
    let middle = textureLoad(flow, id, 0);
    let v = middle.xyz;
    let gate = walls(id, c);
    var before: array<vec3f, 3>;
    var after: array<vec3f, 3>;
    var divergence = 0.0;
    for (var a = 0; a < 3; a++) {
        var step = vec3i(0);
        step[a] = 1;
        before[a] = textureLoad(flow, max(at - step, vec3i(0)), 0).xyz;
        after[a] = textureLoad(flow, min(at + step, last), 0).xyz;
        let in_face = 0.5 * (v[a] + before[a][a]) * gate.low[a];
        let out_face = 0.5 * (v[a] + after[a][a]) * gate.high[a];
        divergence += (out_face - in_face) / c.size[a];
    }
    if gate.solid { divergence = 0.0; }
    let jet = thrown(c.center);
    divergence -= jet.weight * jet.flow.x / BLOCK + swelling(middle.w);
    source[id.x + n.x * (id.y + n.y * id.z)] = divergence;
    let r = 0.5 / c.size;
    let w = vec3f(
        (after[1].z - before[1].z) * r.y - (after[2].y - before[2].y) * r.z,
        (after[2].x - before[2].x) * r.z - (after[0].z - before[0].z) * r.x,
        (after[0].y - before[0].y) * r.x - (after[1].x - before[1].x) * r.y);
    textureStore(out_flow, id, vec4f(w, length(w)));
}

fn pressure_at(at: vec3i, n: vec3i) -> f32 {
    if any(at < vec3i(0)) || any(at >= n) { return 0.0; }
    return pressure[u32(at.x + n.x * (at.y + n.y * at.z))];
}

// Takes the pressure's slope from the velocity.
@compute @workgroup_size(4, 4, 4)
fn project(@builtin(global_invocation_id) id: vec3u) {
    let n = vec3i(steam.flow_cells);
    let at = vec3i(id);
    if any(at >= n) { return; }
    let c = cell(id);
    var f = textureLoad(flow, id, 0);
    let gate = walls(id, c);
    if gate.solid { textureStore(out_flow, id, vec4f(0.0)); return; }
    let here = pressure_at(at, n);
    let offset = array<u32, 3>(id.x, u32(n.x) + id.y, u32(n.x + n.y) + id.z);
    for (var a = 0; a < 3; a++) {
        var step = vec3i(0);
        step[a] = 1;
        let couple = axes[offset[a]];
        let low = (here - pressure_at(at - step, n)) * couple.z * couple.y;
        let high = (pressure_at(at + step, n) - here) * couple.w * couple.y;
        f[a] -= 0.5 * (low * gate.low[a] + high * gate.high[a]);
        if gate.low[a] < 0.5 { f[a] = max(f[a], 0.0); }
        if gate.high[a] < 0.5 { f[a] = min(f[a], 0.0); }
    }
    textureStore(out_flow, id, f);
}
