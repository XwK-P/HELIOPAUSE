// The box of air the steam moves in. Mirrors `SteamUniform` in src/passes/steam.rs.
// Cells are smallest at the ground where the exhaust leaves the bucket and grow away from it.
// The including shader declares `steam`.

struct Steam {
    center: vec3f,          // where the cells are smallest
    dt: f32,                // of the last step
    stretch: vec3f,         // distance over which cells start to grow
    time: f32,
    first: vec3f,
    level: f32,             // how hard the jet blows: `jet_strength` in src/lib.rs
    span: vec3f,
    deluge: f32,            // water flow over rated
    cells: vec3f,
    vent: f32,              // cold vapor from the tank, over a strong vent
    light_cells: vec3f,
    chill: f32,             // cold oxygen from the nozzle, over a strong flow
    wind: vec3f,            // 10 m above the ground
    tick: f32,              // steps since the start, 0 on the first
    nozzle: vec3f,
    nozzle_radius: f32,
    impact: vec3f,
    trench_half: f32,
    exit: vec3f,
    trench_floor: f32,
    vent_place: vec3f,
    reach: f32,             // how far from the bucket the exhaust has got since it began to flow, m
    trench_x: vec2f,
    exit_half: vec2f,       // half width, half height
    layer_age: vec2f,       // seconds since each layer of detail was laid down
    layer_weight: vec2f,
    layer_shift: array<vec4f, 2>,
    since: f32,             // time from the last step to this picture,
    passed: f32,            // and from the last picture to this one
    spare: vec2f,
    turbine: vec4f,         // where the turbine's exhaust pipe ends, and its flow, kg/s
    clusters: array<vec4f, 4>,  // brightness-weighted places of the fire's parts
    flow_cells: vec3f,      // of the grid that the air moves in, which may be finer than `cells`
}

// Which of the fire's four parts an emitter belongs to.
fn fire_part(emitter: u32) -> u32 {
    return select(emitter - 6u, emitter / 4u, emitter < 8u);
}

fn asinh3(v: vec3f) -> vec3f { return sign(v) * log(abs(v) + sqrt(v * v + 1.0)); }

fn grid_uv(p: vec3f) -> vec3f {
    return (asinh3((p - steam.center) / steam.stretch) - steam.first) / steam.span;
}

// The same, and the mean size of a cell there, m.
fn grid_place(p: vec3f) -> vec4f {
    let v = (p - steam.center) / steam.stretch;
    let root = sqrt(v * v + 1.0);
    let uv = (sign(v) * log(abs(v) + root) - steam.first) / steam.span;
    return vec4f(uv, dot(root, steam.stretch * steam.span / steam.cells) / 3.0);
}

fn grid_point(uv: vec3f) -> vec3f {
    return steam.center + steam.stretch * sinh(steam.first + uv * steam.span);
}

// Size of a cell of the finest grid at `p`, per axis.
fn cell_size(p: vec3f) -> vec3f {
    let d = (p - steam.center) / steam.stretch;
    return steam.stretch * steam.span / steam.cells * sqrt(1.0 + d * d);
}

// The same for the grid that the air moves in.
fn flow_cell_size(p: vec3f) -> vec3f { return cell_size(p) * (steam.cells / steam.flow_cells); }

fn box_low() -> vec3f { return grid_point(vec3f(0.0)); }
fn box_high() -> vec3f { return grid_point(vec3f(1.0)); }

fn wind_at(height: f32) -> vec3f {
    return steam.wind * pow(clamp(height, 0.3, 40.0) * 0.1, 0.2);
}

// 0 deep inside the box, 1 at its open sides, so that nothing ends in a flat wall.
fn near_edge(uv: vec3f) -> f32 {
    let side = max(abs(uv.x - 0.5), abs(uv.z - 0.5)) * 2.0;
    // The tower would climb on, so its top thins out over a longer way.
    return max(smoothstep(0.88, 0.99, side), smoothstep(0.83, 0.99, uv.y));
}
