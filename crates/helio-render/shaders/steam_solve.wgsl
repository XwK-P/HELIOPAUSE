// Finds the pressure that keeps the air from piling up: one multigrid cycle per step,
// starting from the last step's pressure. Every level lives in the same two buffers.
//!include steam_grid
//!include steam_gates

struct Level {
    size: vec3u,
    base: u32,
    coarse_size: vec3u,
    coarse_base: u32,
    axes: u32,
    coarse_axes: u32,
    pad: vec2u,
}

@group(0) @binding(0) var<uniform> steam: Steam;
@group(0) @binding(1) var<storage, read> axes: array<vec4f>;
@group(0) @binding(2) var<storage, read_write> pressure: array<f32>;
@group(0) @binding(3) var<storage, read_write> source: array<f32>;
@group(0) @binding(4) var<storage, read> gates: array<u32>;
@group(1) @binding(0) var<uniform> level: Level;

fn index(id: vec3u) -> u32 { return level.base + id.x + level.size.x * (id.y + level.size.y * id.z); }

struct Stencil { low: vec3f, high: vec3f, walls: bool }

fn stencil(id: vec3u) -> Stencil {
    let x = axes[level.axes + id.x];
    let y = axes[level.axes + level.size.x + id.y];
    let z = axes[level.axes + level.size.x + level.size.y + id.z];
    var s = Stencil(vec3f(x.z, y.z, z.z), vec3f(x.w, y.w, z.w), false);
    let p = vec3f(x.x, y.x, z.x);
    let h = vec3f(x.y, y.y, z.y);
    if near_solids(p, h) {
        let f = faces(index(id), level.size.x, level.size.x * level.size.y);
        s = Stencil(s.low * f.low, s.high * f.high, true);
    }
    return s;
}

// Pressure is zero on the box's open sides, so that air may cross them.
fn pull(id: vec3u, s: Stencil) -> f32 {
    let i = index(id);
    let row = level.size.x;
    let slab = row * level.size.y;
    var sum = 0.0;
    if id.x > 0u { sum += s.low.x * pressure[i - 1u]; }
    if id.y > 0u { sum += s.low.y * pressure[i - row]; }
    if id.z > 0u { sum += s.low.z * pressure[i - slab]; }
    if id.x + 1u < level.size.x { sum += s.high.x * pressure[i + 1u]; }
    if id.y + 1u < level.size.y { sum += s.high.y * pressure[i + row]; }
    if id.z + 1u < level.size.z { sum += s.high.z * pressure[i + slab]; }
    return sum;
}

fn weight(s: Stencil) -> f32 { return dot(s.low + s.high, vec3f(1.0)); }

fn relax(half_id: vec3u, color: u32) {
    let id = vec3u(half_id.x * 2u + ((half_id.y + half_id.z + color) & 1u), half_id.yz);
    if any(id >= level.size) { return; }
    let s = stencil(id);
    let w = weight(s);
    let i = index(id);
    if w <= 1e-9 { pressure[i] = 0.0; return; }
    pressure[i] = (pull(id, s) - source[i]) / w;
}

@compute @workgroup_size(4, 4, 4)
fn relax_red(@builtin(global_invocation_id) id: vec3u) { relax(id, 0u); }

@compute @workgroup_size(4, 4, 4)
fn relax_black(@builtin(global_invocation_id) id: vec3u) { relax(id, 1u); }

fn left_over(id: vec3u) -> f32 {
    let s = stencil(id);
    let w = weight(s);
    if w <= 1e-9 { return 0.0; }
    let i = index(id);
    return source[i] - (pull(id, s) - w * pressure[i]);
}

// Hands what is still wrong to the next coarser level.
@compute @workgroup_size(4, 4, 4)
fn restrict_error(@builtin(global_invocation_id) id: vec3u) {
    if any(id >= level.coarse_size) { return; }
    var sum = 0.0;
    for (var k = 0u; k < 8u; k++) {
        sum += left_over(id * 2u + vec3u(k & 1u, (k >> 1u) & 1u, k >> 2u));
    }
    let i = level.coarse_base + id.x + level.coarse_size.x * (id.y + level.coarse_size.y * id.z);
    source[i] = sum * 0.125;
    pressure[i] = 0.0;
}

fn coarse_pressure(at: vec3i) -> f32 {
    let n = vec3i(level.coarse_size);
    let c = clamp(at, vec3i(0), n - 1);
    // Zero on the open sides, level at the ground: the value outside mirrors the one inside.
    let open = (at.x != c.x) != ((at.y > c.y) != (at.z != c.z));
    return select(1.0, -1.0, open) * pressure[level.coarse_base + u32(c.x + n.x * (c.y + n.y * c.z))];
}

@compute @workgroup_size(4, 4, 4)
fn add_correction(@builtin(global_invocation_id) id: vec3u) {
    if any(id >= level.size) { return; }
    let s = stencil(id);
    if weight(s) <= 1e-9 { return; }
    let near = vec3i(id / 2u);
    // Beside a wall only the cell's own parent counts: the others may lie behind it.
    if s.walls { pressure[index(id)] += coarse_pressure(near); return; }
    let side = vec3i(id & vec3u(1u)) * 2 - 1;
    var sum = 0.0;
    for (var k = 0; k < 8; k++) {
        let pick = vec3i(k & 1, (k >> 1) & 1, k >> 2);
        let w = select(vec3f(0.75), vec3f(0.25), pick == vec3i(1));
        sum += w.x * w.y * w.z * coarse_pressure(near + side * pick);
    }
    pressure[index(id)] += sum;
}

// A change of the time step scales the pressure, which is kept in units of velocity times length.
@compute @workgroup_size(4, 4, 4)
fn rescale(@builtin(global_invocation_id) id: vec3u) {
    if any(id >= level.size) { return; }
    pressure[index(id)] *= steam.dt / max(steam.previous_dt, 1e-4);
}
