// The burning exhaust: what it gives off and hides at any point.
// The including shader declares `jet_table` (3D, from helio-render-plume) and includes frame and noise.

// Mirrors JetTable::new in helio-render-plume.
const JET_RADIUS_GROWTH: f32 = 0.145;
const JET_TABLE_SCALE: f32 = 64.0;      // stored emission is this much smaller, to fit 16-bit floats

struct Fire {
    glow: vec3f,        // cd/m² per meter
    extinction: f32,    // 1/m
}

fn jet_length() -> f32 { return frame.nozzle.y - frame.impact.y; }
fn jet_table_radius(x: f32) -> f32 { return 1.5 * frame.nozzle_radius + JET_RADIUS_GROWTH * x; }
// Mirrors pressure_level there.
fn jet_level() -> f32 { return pow(max(frame.engine_level, 0.0) / 1.228, 1.0 / 2.087); }

// The deflector's face slopes, so under the jet's far edge it lies this much lower than under its middle, m.
const PLATE_FALLS: f32 = 0.6;

// The free jet between nozzle and deflector. The gas crosses it in two milliseconds, so its core
// stands still to the eye; only the slow outer mantle is seen to move.
fn free_jet(p: vec3f) -> Fire {
    let x = frame.nozzle.y - p.y;
    if x < -0.4 || x > jet_length() + PLATE_FALLS { return Fire(vec3f(0.0), 0.0); }
    let d = p.xz - frame.nozzle.xz;
    var r = length(d);
    if x < 0.0 { return nozzle_throat_glow(x, r); }
    let reach = jet_table_radius(x);
    if r >= reach { return Fire(vec3f(0.0), 0.0); }
    let outer = smoothstep(0.35, 1.0, r / (frame.nozzle_radius + 0.03 * x));
    let q = vec3f(d.x * 5.0, x * 1.6 - frame.time * 26.0, d.y * 5.0);
    let n = noise3(q) + 0.5 * noise3(q * 2.3 + 11.0) - 0.75;
    let grown = smoothstep(0.1, 2.5, x);
    r = max(r * (1.0 - 0.38 * outer * grown * n) , 0.0);
    let level = jet_level();
    let uvw = vec3f(x / jet_length(), r / reach, level);
    let t = textureSampleLevel(jet_table, linear_clamp, uvw, 0.0);
    let streak = 1.0 + outer * (0.35 + 0.45 * grown) * n * 1.3;
    // Too weak a jet doesn't strike the plate (`strike`): it thins out above it.
    let lands = smoothstep(0.14, 0.20, frame.engine_level);
    let fade = smoothstep(0.0, 0.16, level) * mix(1.0 - smoothstep(-1.2, 0.3, x - jet_length() + 0.8 * n), 1.0, lands);
    return Fire(t.rgb * (JET_TABLE_SCALE * frame.fire_dial * streak * fade), t.a * fade);
}

// Looking up into the bell: hotter gas toward the throat.
fn nozzle_throat_glow(x: f32, r: f32) -> Fire {
    let up = -x / 0.4;
    if r > frame.nozzle_radius * mix(0.97, 0.5, up) { return Fire(vec3f(0.0), 0.0); }
    let level = jet_level();
    let exit = textureSampleLevel(jet_table, linear_clamp, vec3f(0.002, 0.1, level), 0.0);
    let fade = smoothstep(0.0, 0.16, level);
    return Fire(exit.rgb * (JET_TABLE_SCALE * frame.fire_dial * exp2(6.0 * up) * fade), exit.a * fade);
}

// Where the jet stops against the deflector's sloping face, its gas reheats to 2,770 K: a small flat patch,
// the brightest place on the stand, as wide as the jet and drawn out the way the gas goes. It ends where the jet's
// edge meets the plate, so the last bright spot 0.4 m above it stays clear. The water puts out whatever goes on.
// Its light is `strike_light` in src/passes/plume.rs.
fn strike(p: vec3f) -> Fire {
    let level = frame.engine_level;
    if level <= 0.14 { return Fire(vec3f(0.0), 0.0); }
    let q = p - frame.impact;
    let off = (q.x + q.y) * 0.7071;             // out of the plate
    let down = (q.x - q.y) * 0.7071;            // along it, the way the gas goes
    let n = noise3(vec3f(down * 7.0 - frame.time * 23.0, off * 9.0, q.z * 7.0)) - 0.5;
    let m = noise3(vec3f(down * 17.0 - frame.time * 31.0, off * 20.0, q.z * 17.0)) - 0.5;
    let u = vec2f(down / select(STRIKE_LENGTH.x, STRIKE_LENGTH.y, down > 0.0), q.z / STRIKE_WIDTH);
    let far = dot(u, u) * (1.0 + 0.9 * (n + 0.6 * m) * smoothstep(0.3, 2.0, dot(u, u)));
    let above = (off - 0.05 * max(down, 0.0)) / STRIKE_LAYER - 1.0;
    let high = above * above;
    // Even inside, with a clear edge all around.
    let heat = exp(-far * far - high * high);
    let strength = clamp((level - 0.14) / 0.06, 0.0, 1.0) * level;
    let tint = mix(vec3f(2.15, 0.70, 0.02), vec3f(1.90, 0.79, 0.12), heat);
    return Fire(tint * (STRIKE_GLOW * frame.fire_dial * strength * heat), 0.0);
}
// The patch covers PRP-M22's 0.31 m² in a layer 6 cm thick. From its middle, m: up and down the plate, to each side, and
// half its thickness.
const STRIKE_LENGTH = vec2f(0.24, 0.56);
const STRIKE_WIDTH: f32 = 0.28;
const STRIKE_LAYER: f32 = 0.032;
// cd/m² per meter. Adds up to the 4,400 cd of PRP-M22's worked stand, at 14,000 cd/m² for a look straight at the plate.
const STRIKE_GLOW: f32 = 2.5e5;

// What is left in the engine burns in the open air after shutdown: slow, sooty tongues that hang below the
// lip, and now and then lick up around it. It fills a volume in proportion to the alcohol still running out,
// 1.5 m wide and 2.9 m tall at first. Its light is `LAZY_LIGHT` in src/passes/plume.rs.
fn lazy_flame(p: vec3f) -> Fire {
    if frame.lazy <= 0.0 { return Fire(vec3f(0.0), 0.0); }
    let size = pow(frame.lazy, 1.0 / 3.0);
    // From here on in shares of its size, its flickering too, so that a small flame is as ragged as a large one.
    let q = (p - frame.nozzle) / size;
    let r = length(q.xz);
    let down = -q.y / 2.3;
    let up = max(q.y, 0.0) / 0.62;
    if down > 1.12 || up > 1.0 || r > 1.0 { return Fire(vec3f(0.0), 0.0); }
    let bell = frame.nozzle_radius / size;
    let t = frame.time;
    let turn = atan2(q.z, q.x);
    let sway = noise3(vec3f(q.x * 2.4, q.y * 1.6 - t * 1.7, q.z * 2.4 + 3.0));
    let lick = noise3(vec3f(q.x * 5.5 + sway * 2.0, q.y * 3.0 - t * 4.2, q.z * 5.5));
    let tongue = noise3(vec3f(cos(turn) * 2.6, t * 1.5 - q.y * 1.2, sin(turn) * 2.6));
    // It leaves the bell's mouth, spreads, and ends in a point.
    let wide = mix(min(0.95 * bell, 0.62), 0.80, smoothstep(0.0, 0.38, down)) * (1.0 - 0.8 * smoothstep(0.4, 1.1, down));
    let end = smoothstep(0.85, 1.12, down);
    let hangs = 1.0 - (r / wide) * (r / wide) - 0.9 * down * down - 2.0 * end * end + 0.9 * (tongue - 0.6) * smoothstep(0.0, 0.4, down);
    let off = max(r - bell, 0.0) / 0.2;
    let top = smoothstep(0.7, 1.0, up);
    let climbs = 0.05 - off * off - 1.5 * up - 2.0 * top * top + 2.4 * (tongue - 0.45);
    let body = mix(hangs, climbs, smoothstep(-0.10, 0.04, q.y)) + 1.7 * (sway - 0.5) + 1.1 * (lick - 0.5);
    let heat = smoothstep(0.05, 1.25, body);
    if heat <= 0.0 { return Fire(vec3f(0.0), 0.0); }
    let tint = mix(vec3f(2.6, 0.63, 0.02), vec3f(1.95, 0.80, 0.08), heat);
    // The very last of it dims as well, or its place would still glow for a moment after it is gone.
    let left = smoothstep(0.0, 0.01, frame.lazy);
    return Fire(tint * (LAZY_GLOW * frame.fire_dial * left * heat * heat), 0.4 * left * heat);
}
const LAZY_GLOW: f32 = 3.3e4;   // cd/m² per meter: soot at 1,700 K (PRP-M22, leftover flame)

// Sparks the igniter throws down through the nozzle, as streaks of light seen along a ray.
fn sparks(o: vec3f, d: vec3f, end: f32) -> vec3f {
    if frame.igniter <= 0.0 { return vec3f(0.0); }
    let mouth = frame.nozzle + vec3f(0.0, 0.25, 0.0);
    let near = dot(mouth - o, d);
    if near < 0.0 || length(o + d * near - mouth) > 5.0 { return vec3f(0.0); }
    var light = vec3f(0.0);
    for (var i = 0; i < 40; i++) {
        let clock = frame.time * 1.6 + hash3(vec3i(i, 1, 0));
        let life = i32(floor(clock));
        let age = fract(clock) * SPARK_LIFE;
        let h = vec3f(hash3(vec3i(i, life, 1)), hash3(vec3i(i, life, 2)), hash3(vec3i(i, life, 3)));
        let turn = h.x * 2.0 * PI;
        let out = 1.7 * h.y;
        let v = vec3f(cos(turn) * out, -3.0 - 6.0 * h.z, sin(turn) * out);
        let now = mouth + v * age - vec3f(0.0, 4.9 * age * age, 0.0);
        let tail = now - (v - vec3f(0.0, 9.8 * age, 0.0)) * 0.012;
        // Nearest the ray passes to the streak.
        let side = normalize(cross(now - tail, d) + 1e-6);
        let gap = abs(dot(now - o, side));
        let ahead = normalize(cross(side, d));
        let a = dot(now - o, ahead);
        let b = dot(tail - o, ahead);
        let along = max(max(-max(a, b), min(a, b)), 0.0);
        let far = dot(now - o, d);
        if far > end { continue; }
        let width = max(0.004, frame.pixel_angle * far * 0.7);
        let shape = exp(-(gap * gap + along * along) / (width * width));
        light += vec3f(2.0, 0.78, 0.13) * (shape * (0.004 / width) * exp(-age * 4.0));
    }
    return light * (SPARK_GLOW * frame.igniter);
}
const SPARK_LIFE: f32 = 0.3;    // s
// cd/m². Together the 40 streaks give the igniter's 50 cd, `small_light` in src/passes/plume.rs.
const SPARK_GLOW: f32 = 3.4e3;
