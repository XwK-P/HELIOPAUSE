// Moves the steam by one step: carry, push, make it free of divergence.
// `flow` holds velocity in xyz (m/s) and steam in w: the share of source fluid in the air.
// Negative w is cold oxygen vapor, which sinks. Both are carried the same way.
//!include steam_grid
//!include steam_solid
//!include noise

@group(0) @binding(0) var<uniform> steam: Steam;
@group(0) @binding(1) var linear_clamp: sampler;
@group(0) @binding(2) var<storage, read> axes: array<vec4f>;   // center, width, coupling to the cell before, after
@group(1) @binding(0) var flow: texture_3d<f32>;
@group(1) @binding(1) var ahead: texture_3d<f32>;
@group(1) @binding(2) var spin: texture_3d<f32>;
@group(1) @binding(3) var<storage, read> pressure: array<f32>;
@group(1) @binding(4) var out_flow: texture_storage_3d<rgba16float, write>;
@group(1) @binding(5) var<storage, read_write> source: array<f32>;

const RISE: f32 = 7.0;          // upward pull on undiluted steam, m/s2
const CURL: f32 = 0.07;         // vorticity confinement
const TOP_SPEED: f32 = 45.0;
const JET_SPEED: f32 = 30.0;
const BLOCK: f32 = 1.6;         // length of the region that throws the steam, m

struct Cell { center: vec3f, size: vec3f }

fn cell(id: vec3u) -> Cell {
    let n = vec3u(steam.cells);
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
    if any(id >= vec3u(steam.cells)) { return; }
    let p = cell(id).center;
    if steam.tick < 0.5 { textureStore(out_flow, id, still_air(p)); return; }
    let v = textureLoad(flow, id, 0).xyz;
    textureStore(out_flow, id, sample_flow(flow, departure(p, v)));
}

// Sharpens the carried value with what the trip back shows was lost, within the range it came from.
fn corrected(id: vec3u, p: vec3f) -> vec4f {
    let now = textureLoad(flow, id, 0);
    let moved = textureLoad(ahead, id, 0);
    let back = sample_flow(ahead, p + steam.dt * moved.xyz);
    let start_at = grid_uv(departure(p, now.xyz));
    if any(start_at < vec3f(0.0)) || any(start_at > vec3f(1.0)) { return moved; }
    let base = vec3i(floor(start_at * steam.cells - 0.5));
    let last = vec3i(steam.cells) - 1;
    var low = vec4f(1e9);
    var high = vec4f(-1e9);
    for (var i = 0; i < 8; i++) {
        let c = textureLoad(flow, clamp(base + vec3i(i & 1, (i >> 1) & 1, i >> 2), vec3i(0), last), 0);
        low = min(low, c);
        high = max(high, c);
    }
    // The velocity gets less of it: fully sharpened, neighboring cells start to jitter against each other.
    return clamp(moved + vec4f(0.25, 0.25, 0.25, 0.5) * (now - back), low, high);
}

// Keeps small eddies turning that the grid would otherwise smear out.
fn confinement(id: vec3u, size: vec3f) -> vec3f {
    let at = vec3i(id);
    let last = vec3i(steam.cells) - 1;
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

struct Source { weight: f32, flow: vec4f }

// The mixture of exhaust and flash-boiled water leaving the bucket along +x.
fn thrown(p: vec3f) -> Source {
    if steam.level <= 0.001 { return Source(0.0, vec4f(0.0)); }
    let along = p.x - steam.exit.x + 0.6;
    let across = vec2f(p.z / (steam.exit_half.x + 0.5), (p.y - steam.exit.y) / (steam.exit_half.y + 0.2));
    let r = length(across);
    let inside = smoothstep(1.15, 0.8, r) * smoothstep(-0.1, 0.2, along) * smoothstep(BLOCK + 0.3, BLOCK, along);
    let t = steam.time;
    let gust = vec3f(noise3(vec3f(p.yz * 0.9, t * 9.0)), noise3(vec3f(p.zy * 0.9 + 31.0, t * 8.0)), noise3(vec3f(p.yz * 0.9 - 17.0, t * 8.0))) - 0.5;
    let speed = JET_SPEED * sqrt(steam.level);
    let v = speed * vec3f(1.0 + 0.5 * gust.x, 0.12 + 0.4 * gust.y, 0.7 * gust.z);
    let wet = clamp(steam.deluge, 0.15, 1.2);
    return Source(inside, vec4f(v, (0.55 + 0.65 * smoothstep(0.7, 0.1, r)) * wet * (0.8 + 0.5 * gust.x)));
}

// The exhaust keeps pushing along the trench after it has left the bucket.
fn trench_push(p: vec3f, v: vec3f) -> vec3f {
    if steam.level <= 0.001 { return vec3f(0.0); }
    let along = (p.x - steam.exit.x) / (steam.trench_x.y - steam.exit.x + 4.0);
    // Air all around is drawn along with it, which keeps the stand clear.
    let near = exp(-max(p.y, 0.0) / 7.0 - p.z * p.z / 60.0) * smoothstep(-8.0, 0.0, p.x) * smoothstep(20.0, 6.0, p.x);
    let drawn = vec3f(3.0 * near * steam.level * smoothstep(5.0, 1.5, v.x), 0.0, 0.0);
    if along < 0.0 || along > 1.0 { return drawn; }
    let half = vec2f(1.6 + 1.6 * along, 1.4 + 1.6 * along);
    let core = exp(-2.0 * dot(vec2f(p.z, p.y - 1.0) / half, vec2f(p.z, p.y - 1.0) / half));
    let goal = JET_SPEED * sqrt(steam.level) * (1.0 - 0.45 * along);
    return drawn + vec3f(max(goal - v.x, 0.0) * core * 4.0 * (1.0 - along), 0.0, 0.0);
}

fn shake(q: vec3f) -> vec3f {
    return vec3f(noise3(q), noise3(q.yzx + 19.0), noise3(q.zxy - 23.0)) - 0.5;
}

// Eddies between the size of a cell and the size of the stream, which start the billows rolling.
// They travel with the stream and grow with the distance from the bucket.
fn eddies(p: vec3f, w: f32) -> vec3f {
    let away = max(p.x - steam.exit.x, 0.0);
    let present = smoothstep(0.004, 0.05, w) * sqrt(min(steam.level, 1.0));
    if present <= 0.0 || away > 70.0 { return vec3f(0.0); }
    let t = steam.time;
    let near = shake((p - vec3f(13.0 * t, 1.5 * t, 0.0)) / 1.3) * 70.0 * exp(-away / 9.0);
    let far = shake((p - vec3f(5.0 * t, 2.0 * t, 0.0)) / 4.0) * 26.0 * exp(-away / 28.0);
    return (near + far) * present;
}

// Steam gained per second from boiling around the bucket and from spray over the wet ground.
fn boil(p: vec3f) -> vec4f {
    if steam.level <= 0.001 || steam.deluge <= 0.0 { return vec4f(0.0); }
    let d = p - vec3f(steam.exit.x - 1.0, 0.6, 0.0);
    let bubble = noise3(vec3f(p * 0.8) + vec3f(0.0, -steam.time * 2.0, 0.0));
    let around = exp(-dot(d / vec3f(3.2, 1.3, 2.9), d / vec3f(3.2, 1.3, 2.9))) * smoothstep(0.35, 0.75, bubble);
    // Water in the trench flashes along its whole length.
    let q = vec2f(p.z / 2.6, (p.y - 1.0) / 1.5);
    let trench = exp(-dot(q, q)) * smoothstep(4.0, 11.0, p.x) * smoothstep(26.0, 16.0, p.x) * smoothstep(0.35, 0.7, bubble);
    let spray = exp(-p.y * 2.2) * exp(-pow(p.z / 6.0, 2.0)) * smoothstep(-3.0, 3.0, p.x) * smoothstep(34.0, 14.0, p.x)
        * smoothstep(0.42, 0.7, noise3(vec3f(p.xz * 0.35, steam.time * 0.5)));
    let strength = min(steam.deluge, 1.2) * sqrt(steam.level);
    return vec4f(0.0, around * 1.5 + trench * 12.0, 0.0, around * 0.45 + trench * 1.2 + spray * 0.05) * strength;
}

// Cold vapor falling from the tank's vent and, before ignition, from the nozzle.
fn cold(p: vec3f) -> Source {
    let h = cell_size(p);
    let a = p - steam.vent_place - vec3f(0.0, 0.25, 0.0);
    let vent_size = max(vec3f(0.35), h * 0.9);
    let vent = exp(-dot(a / vent_size, a / vent_size)) * steam.vent;
    let b = p - steam.nozzle + vec3f(0.0, 0.3, 0.0);
    let drip_size = max(vec3f(steam.nozzle_radius), h * 0.8);
    let drip = exp(-dot(b / drip_size, b / drip_size)) * steam.chill * (1.0 - smoothstep(0.02, 0.1, steam.level));
    let pulse = 0.7 + 0.6 * noise3(vec3f(steam.time * 2.3, 0.5, 0.5));
    return Source(clamp(vent + drip, 0.0, 1.0), vec4f(vent * 1.2 * pulse, 0.6 * vent - 2.5 * drip, vent * 0.9, -0.10 * pulse));
}

@compute @workgroup_size(4, 4, 4)
fn push(@builtin(global_invocation_id) id: vec3u) {
    if any(id >= vec3u(steam.cells)) { return; }
    let c = cell(id);
    let p = c.center;
    if near_solids(p, c.size) && is_solid(p, c.size) { textureStore(out_flow, id, vec4f(0.0)); return; }
    if p.y < 0.0 && is_solid(p, c.size) { textureStore(out_flow, id, vec4f(0.0)); return; }
    var f = corrected(id, p);
    let dt = steam.dt;

    // Spray near the ground is heavy with water and stays down.
    let lift = f.w * select(1.0, smoothstep(0.0, 4.0, p.y) * 0.8 + 0.2, f.w > 0.0);
    var push = vec3f(0.0, RISE * lift / (1.0 + 0.6 * abs(lift)), 0.0) + trench_push(p, f.xyz);
    push += confinement(id, c.size) + eddies(p, f.w);
    let rough = exp(-p.y * 1.5) * 0.8;
    f = vec4f(f.xyz + dt * push, f.w);
    f = vec4f(f.xyz * vec3f(1.0 - dt * rough, 1.0, 1.0 - dt * rough), f.w);

    let gain = boil(p);
    f = vec4f(f.xyz + dt * gain.xyz, min(f.w + dt * gain.w, max(f.w, 0.9)));
    let jet = thrown(p);
    f = mix(f, jet.flow, jet.weight);
    let vapor = cold(p);
    f = mix(f, vec4f(f.xyz + vapor.flow.xyz * dt * 8.0, vapor.flow.w), vapor.weight * min(dt * 12.0, 1.0));

    // Mixing with dry air takes the thinnest steam first.
    f.w = sign(f.w) * max(abs(f.w) * (1.0 - dt * 0.012) - dt * 0.0009, 0.0);
    let edge = near_edge(grid_uv(p));
    f = mix(f, still_air(p), min(edge * edge * dt * 3.0, 1.0));
    let speed = length(f.xyz);
    f = vec4f(f.xyz * min(1.0, TOP_SPEED / max(speed, 1e-3)), f.w);
    textureStore(out_flow, id, f);
}

fn closed(at: vec3i, p: vec3f, h: vec3f) -> bool {
    return at.y < 0 || is_solid(p, h);
}

// Divergence for the pressure solver, and the spin that `push` feeds next time.
@compute @workgroup_size(4, 4, 4)
fn measure(@builtin(global_invocation_id) id: vec3u) {
    let n = vec3u(steam.cells);
    if any(id >= n) { return; }
    let c = cell(id);
    let at = vec3i(id);
    let last = vec3i(n) - 1;
    let v = textureLoad(flow, id, 0).xyz;
    let walls = near_solids(c.center, c.size) || c.center.y < 0.4;
    var before: array<vec3f, 3>;
    var after: array<vec3f, 3>;
    var divergence = 0.0;
    for (var a = 0; a < 3; a++) {
        var step = vec3i(0);
        step[a] = 1;
        before[a] = textureLoad(flow, max(at - step, vec3i(0)), 0).xyz;
        after[a] = textureLoad(flow, min(at + step, last), 0).xyz;
        var in_face = 0.5 * (v[a] + before[a][a]);
        var out_face = 0.5 * (v[a] + after[a][a]);
        if walls {
            var d = vec3f(0.0);
            d[a] = c.size[a];
            if closed(at - step, c.center - d, c.size) { in_face = 0.0; }
            if closed(at + step, c.center + d, c.size) { out_face = 0.0; }
        }
        divergence += (out_face - in_face) / c.size[a];
    }
    if walls && is_solid(c.center, c.size) { divergence = 0.0; }
    let jet = thrown(c.center);
    divergence -= jet.weight * jet.flow.x / BLOCK;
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
    let n = vec3i(steam.cells);
    let at = vec3i(id);
    if any(at >= n) { return; }
    let c = cell(id);
    var f = textureLoad(flow, id, 0);
    let walls = near_solids(c.center, c.size) || c.center.y < 0.4;
    if walls && is_solid(c.center, c.size) { textureStore(out_flow, id, vec4f(0.0)); return; }
    let here = pressure_at(at, n);
    let offset = array<u32, 3>(id.x, u32(n.x) + id.y, u32(n.x + n.y) + id.z);
    for (var a = 0; a < 3; a++) {
        var step = vec3i(0);
        step[a] = 1;
        var d = vec3f(0.0);
        d[a] = c.size[a];
        let couple = axes[offset[a]];
        let shut_low = walls && closed(at - step, c.center - d, c.size);
        let shut_high = walls && closed(at + step, c.center + d, c.size);
        let low = (here - pressure_at(at - step, n)) * couple.z * couple.y;
        let high = (pressure_at(at + step, n) - here) * couple.w * couple.y;
        f[a] -= 0.5 * (select(low, 0.0, shut_low) + select(high, 0.0, shut_high));
        if shut_low { f[a] = max(f[a], 0.0); }
        if shut_high { f[a] = min(f[a], 0.0); }
    }
    textureStore(out_flow, id, f);
}
