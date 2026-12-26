// The burning exhaust: what it gives off and hides at any point.
// The including shader declares `jet_table` (3D, from helio-render-plume) and includes frame and noise.

// Mirrors JetTable::new in helio-render-plume.
const JET_RADIUS_GROWTH: f32 = 0.145;
const JET_TABLE_SCALE: f32 = 1024.0;    // stored emission is this much smaller, to fit 16-bit floats

struct Fire {
    glow: vec3f,        // cd/m² per meter
    extinction: f32,    // 1/m
}

fn jet_length() -> f32 { return frame.nozzle.y - frame.impact.y; }
fn jet_table_radius(x: f32) -> f32 { return 1.5 * frame.nozzle_radius + JET_RADIUS_GROWTH * x; }

// The free jet between nozzle and deflector. The gas crosses it in two milliseconds, so its core
// stands still to the eye; only the slow outer mantle is seen to move.
fn free_jet(p: vec3f) -> Fire {
    let x = frame.nozzle.y - p.y;
    if x < -0.4 || x > jet_length() { return Fire(vec3f(0.0), 0.0); }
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
    let level = sqrt(max(frame.engine_level, 0.0) / 1.1);
    let uvw = vec3f(x / jet_length(), r / reach, level);
    let t = textureSampleLevel(jet_table, linear_clamp, uvw, 0.0);
    let streak = 1.0 + outer * (0.35 + 0.45 * grown) * n * 1.3;
    let fade = smoothstep(0.0, 0.16, level);
    return Fire(t.rgb * (JET_TABLE_SCALE * streak * fade), t.a * fade);
}

// Looking up into the bell: hotter gas toward the throat.
fn nozzle_throat_glow(x: f32, r: f32) -> Fire {
    let up = -x / 0.4;
    if r > frame.nozzle_radius * mix(0.97, 0.5, up) { return Fire(vec3f(0.0), 0.0); }
    let level = sqrt(max(frame.engine_level, 0.0) / 1.1);
    let exit = textureSampleLevel(jet_table, linear_clamp, vec3f(0.002, 0.1, level), 0.0);
    return Fire(exit.rgb * (JET_TABLE_SCALE * exp2(6.0 * up)), exit.a);
}

// The exhaust after the bucket has turned it: a flat, torn sheet of flame that runs along the trench.
// Mirrors `turned_light` in src/passes/plume.rs.
fn turned_exhaust(p: vec3f) -> Fire {
    let level = frame.engine_level;
    if level < 0.02 { return Fire(vec3f(0.0), 0.0); }
    let a = frame.impact;
    let b = frame.bucket_exit;
    var along: f32;     // meters from the impact
    var across: f32;    // meters from the middle of the sheet, upward
    if p.x < b.x {
        let q = vec2f((b.x - p.x) / (b.x - a.x), (a.y - p.y) / (a.y - b.y));
        if q.y < -0.4 { return Fire(vec3f(0.0), 0.0); }
        along = atan2(max(q.y, 0.0), q.x) * 1.35;
        across = (1.0 - length(q)) * 0.5 * (a.y - b.y + b.x - a.x) * 0.8;
    } else {
        along = 2.12 + (p.x - b.x);
        across = p.y - b.y - 0.05 * (p.x - b.x);
    }
    let past = max(along - 2.12, 0.0);
    let move_ = vec3f(along * 0.9 - frame.time * 22.0, across * 2.2, p.z * 1.5);
    let warp = noise3(move_ * 0.7 + vec3f(3.1, frame.time * 1.7, 7.7)) - 0.5;
    let n = fbm3(move_ + vec3f(0.0, warp * 2.0, warp * 1.5), 4) - 0.5;
    let thick = 0.20 + 0.10 * along + 0.05 * past;
    let wide = min(0.38 + 0.24 * along, 1.9);
    let u = (across + warp * 0.5 * thick) / thick;
    let v = p.z / wide;
    let shape = exp(-u * u * 1.2 - v * v * v * v) ;
    let body = max(shape + n * (0.9 + 0.16 * past) * smoothstep(0.02, 0.5, shape) - 0.05 - 0.075 * past, 0.0);
    let heat = exp(-past / 3.2) * smoothstep(-0.2, 0.3, along);
    let hot = body * heat;
    // Hot parts are yellow, cooler ones go to deep orange.
    let tint = mix(vec3f(1.95, 0.60, 0.03), vec3f(1.45, 0.88, 0.26), smoothstep(0.1, 0.9, hot));
    return Fire(tint * (TURNED_GLOW * level * hot * (0.25 + hot)), 0.25 * body * heat);
}
const TURNED_GLOW: f32 = 6.5e5;

fn fire(p: vec3f) -> Fire {
    let j = free_jet(p);
    let t = turned_exhaust(p);
    return Fire(j.glow + t.glow, j.extinction + t.extinction);
}
