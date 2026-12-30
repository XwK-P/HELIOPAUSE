// The material library: what each `MaterialId` of helio-shape looks like.
// Call `evaluate_material` from uniform control flow in a fragment shader: it measures the size
// of the pixel on the surface, and drops detail that is finer than that.
//!include noise

struct Surface {
    albedo: vec3f,
    roughness: f32,
    metallic: f32,
    normal: vec3f,
    emission: f32,      // how brightly the material glows, cd/m², times its albedo
    wet: f32,           // share covered by standing water
}

// Where on which part we are.
struct Spot {
    p: vec3f,           // world position
    q: vec3f,           // the same, moved by the part's seed so that no two parts match
    uv: vec2f,
    n: vec3f,
    px: f32,            // meters across one pixel
    uv_px: f32,         // the same step in uv
    chance: f32,        // 0 to 1, one value per part
}

// 1 for detail of this size that covers several pixels, 0 for detail finer than a pixel.
fn seen(size: f32, px: f32) -> f32 { return clamp(size / (2.0 * px) - 1.0, 0.0, 1.0); }

// Share of the pixel that a line covers, `d` meters from its middle.
fn rule(d: f32, half_width: f32, px: f32) -> f32 {
    return clamp((half_width + 0.5 * px - d) / px, 0.0, 1.0) * min(1.0, 2.0 * half_width / px);
}

// One number from 0 to 1 for each place with whole coordinates. Each coordinate comes in times its own of these.
const MIXED = vec3u(0x8da6b343u, 0xd8163841u, 0xcb1ab31fu);
fn corner(mixed: u32) -> f32 { return f32(hash_u(mixed) >> 8u) / 16777216.0; }

// Smooth noise 0 to 1 with a bump per unit, and its slope in yzw.
fn bumps(p: vec3f) -> vec4f {
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let du = 6.0 * f * (1.0 - f);
    let near = bitcast<vec3u>(vec3i(floor(p))) * MIXED;
    let far = near + MIXED;
    let a = corner(near.x ^ near.y ^ near.z);
    let b = corner(far.x ^ near.y ^ near.z);
    let c = corner(near.x ^ far.y ^ near.z);
    let d = corner(far.x ^ far.y ^ near.z);
    let e = corner(near.x ^ near.y ^ far.z);
    let g = corner(far.x ^ near.y ^ far.z);
    let h = corner(near.x ^ far.y ^ far.z);
    let k = corner(far.x ^ far.y ^ far.z);
    let kx = b - a; let ky = c - a; let kz = e - a;
    let kxy = a - b - c + d; let kyz = a - c - e + h; let kzx = a - b - e + g;
    let kxyz = b + c + e + k - a - d - g - h;
    let v = a + kx * u.x + ky * u.y + kz * u.z + kxy * u.x * u.y + kyz * u.y * u.z + kzx * u.z * u.x + kxyz * u.x * u.y * u.z;
    let slope = du * vec3f(kx + kxy * u.y + kzx * u.z + kxyz * u.y * u.z, ky + kyz * u.z + kxy * u.x + kxyz * u.z * u.x, kz + kzx * u.x + kyz * u.y + kxyz * u.x * u.y);
    return vec4f(v, slope);
}

// One layer of noise with bumps of `size` meters, gone to its mean where too small to see.
fn layer(p: vec3f, size: f32, px: f32) -> f32 {
    let k = seen(size, px);
    if k <= 0.0 { return 0.5; }
    return mix(0.5, bumps(p / size).x, k);
}

// Bends the normal by bumps of `size` meters that rise `height` times their size.
fn emboss(n: vec3f, p: vec3f, size: f32, height: f32, px: f32) -> vec3f {
    let k = seen(size, px);
    if k <= 0.0 { return n; }
    let g = bumps(p / size).yzw * height * k;
    return normalize(n - (g - n * dot(g, n)));
}

fn upright(n: vec3f) -> f32 { return sqrt(clamp(1.0 - n.y * n.y, 0.0, 1.0)); }

fn rust_color(a: f32, b: f32) -> vec3f {
    let dark = mix(vec3f(0.058, 0.040, 0.031), vec3f(0.135, 0.077, 0.046), a);
    return mix(dark, vec3f(0.225, 0.125, 0.064), b * b * 0.8);
}

// Paint over primer over steel: chipped, streaked with rust below the chips, dusty on top.
// `wear` runs from 0, freshly painted, to 1, more rust than paint.
fn painted(t: Spot, color: vec3f, wear: f32) -> Surface {
    var s: Surface;
    let large = layer(t.q, 1.1, t.px);
    let middle = layer(t.q, 0.21, t.px);
    let small = layer(t.q + 0.02 * middle, 0.030, t.px);
    let fine = layer(t.q, 0.0085, t.px);
    let edge = (1.0 - smoothstep(0.0, 0.006, min(t.uv.x, t.uv.y))) * seen(0.012, t.px) * 0.12;
    // Chips come in clusters; each is small and ragged.
    let field = 0.20 * large + 0.24 * middle + 0.34 * small + 0.22 * fine + edge;
    let limit = 0.735 - 0.14 * wear;
    let bare = smoothstep(limit, limit + 0.010, field);
    let primed = smoothstep(limit - 0.014, limit - 0.008, field);
    // Rust that has run down from chips a hand's breadth above.
    let side = upright(t.n);
    let above = layer(t.q + vec3f(0.0, 0.16, 0.0), 0.21, t.px);
    let run = layer(vec3f(t.q.x, t.q.y * 0.045, t.q.z), 0.017, t.px);
    let streak = side * smoothstep(0.52, 0.80, above * 0.7 + run * 0.35) * smoothstep(0.30, 0.75, run) * (0.2 + 0.8 * wear);
    let grime = side * smoothstep(0.35, 0.9, 0.5 * run + 0.6 * large);
    let dust = clamp(t.n.y, 0.0, 1.0) * 0.45;
    var c = color * (0.66 + 0.40 * large) * (0.86 + 0.24 * middle) * (1.0 - 0.38 * grime);
    c = mix(c, vec3f(0.21, 0.17, 0.13), dust);
    c = mix(c, vec3f(0.140, 0.080, 0.046), streak * 0.8);
    c = mix(c, vec3f(0.145, 0.078, 0.052), primed);
    s.albedo = mix(c, rust_color(middle, small), bare);
    s.roughness = mix(0.40 + 0.24 * middle + 0.25 * dust, 0.88, max(bare, streak * 0.6));
    s.metallic = 0.0;
    s.normal = emboss(t.n, t.q, 0.012, 0.05 + 0.25 * bare, t.px);
    s.emission = 0.0;
    s.wet = 0.0;
    return s;
}

fn rusty(t: Spot) -> Surface {
    var s: Surface;
    let large = layer(t.q, 0.7, t.px);
    let middle = layer(t.q, 0.13, t.px);
    let small = layer(t.q, 0.02, t.px);
    let run = layer(vec3f(t.q.x, t.q.y * 0.05, t.q.z), 0.02, t.px) * upright(t.n);
    let scale = smoothstep(0.60, 0.68, 0.5 * large + 0.35 * middle + 0.15 * small);
    let c = rust_color(clamp(large * 0.6 + small * 0.6, 0.0, 1.0), clamp(middle * 0.8 + run * 0.35, 0.0, 1.0)) * (0.75 + 0.7 * small);
    s.albedo = mix(c, vec3f(0.085, 0.080, 0.085), scale * 0.8);
    s.roughness = mix(0.90, 0.50, scale);
    s.metallic = 0.35 * scale;
    s.normal = emboss(t.n, t.q, 0.009, 0.30 * (1.0 - 0.7 * scale), t.px);
    return s;
}

fn steel(t: Spot) -> Surface {
    var s: Surface;
    let large = layer(t.q, 0.4, t.px);
    let small = layer(t.q, 0.03, t.px);
    let brushed = layer(vec3f(t.uv.x * 0.08, t.uv.y, t.chance * 50.0), 0.002, t.px);
    let spots = smoothstep(0.66, 0.74, 0.6 * large + 0.4 * small);
    s.albedo = mix(vec3f(0.46, 0.44, 0.41) * (0.65 + 0.5 * large), vec3f(0.17, 0.085, 0.045), spots * 0.8);
    s.roughness = clamp(0.30 + 0.22 * large + 0.12 * (brushed - 0.5) + 0.4 * spots, 0.15, 1.0);
    s.metallic = 0.78 - 0.65 * spots;
    s.normal = emboss(t.n, t.q, 0.025, 0.03, t.px);
    return s;
}

// Nickel heated from the lip up: gray at the very edge, then blue, violet, bronze, straw.
fn heated_nickel(t: Spot) -> Surface {
    var s: Surface;
    let cloud = layer(t.q, 0.09, t.px);
    let soot = layer(vec3f(t.q.x, t.q.y * 0.12, t.q.z), 0.018, t.px);
    let h = t.uv.y + 0.07 * (cloud - 0.5) + 0.03 * (soot - 0.5);
    var tint = mix(vec3f(0.36, 0.34, 0.36), vec3f(0.17, 0.24, 0.42), smoothstep(0.0, 0.035, h));
    tint = mix(tint, vec3f(0.33, 0.20, 0.36), smoothstep(0.05, 0.11, h));
    tint = mix(tint, vec3f(0.50, 0.31, 0.17), smoothstep(0.10, 0.18, h));
    tint = mix(tint, vec3f(0.60, 0.49, 0.29), smoothstep(0.17, 0.27, h));
    tint = mix(tint, vec3f(0.56, 0.54, 0.50), smoothstep(0.26, 0.42, h));
    s.albedo = tint * (0.62 + 0.45 * cloud) * (0.8 + 0.3 * soot);
    s.roughness = 0.26 + 0.20 * cloud + 0.12 * soot;
    s.metallic = 0.80;
    s.normal = emboss(t.n, t.q, 0.010, 0.04, t.px);
    // Its lowest 10 cm glow as hot as the simulation says the lip is.
    let from_lip = t.p - frame.nozzle;
    if frame.lip_glow.w > 0.0 && from_lip.y < 0.10 && length(from_lip.xz) < 2.0 * frame.nozzle_radius {
        s.albedo = mix(s.albedo, frame.lip_glow.rgb, smoothstep(0.0, 0.5, frame.lip_glow.w));
        s.emission = frame.lip_glow.w;
    }
    return s;
}

// Hoarfrost on cold metal. It ends in ragged tongues, and meltwater runs below them.
fn frosted(t: Spot) -> Surface {
    var s: Surface;
    let large = layer(t.q, 0.55, t.px);
    let middle = layer(t.q, 0.09, t.px);
    let small = layer(t.q, 0.014, t.px);
    let run = layer(vec3f(t.q.x, t.q.y * 0.10, t.q.z), 0.045, t.px);
    // On the big tank frost stops near the liquid's surface.
    let full = 13.15 + 0.5 * (run - 0.5) + 0.25 * (large - 0.5);
    let low = select(1.0, smoothstep(0.10, -0.10, t.p.y - full), t.p.y > 12.0 && t.p.y < 14.4 && t.p.x < 0.0);
    let field = 0.36 * large + 0.30 * middle + 0.16 * small + 0.30 * run;
    let frost = low * smoothstep(0.34, 0.45, field);
    let crystals = bumps(t.q / 0.0035).yzw * seen(0.0035, t.px);
    let ice = vec3f(0.80, 0.85, 0.90) * (0.72 + 0.20 * small + 0.18 * middle);
    let metal = vec3f(0.42, 0.44, 0.46) * (0.55 + 0.5 * large) * (0.8 + 0.3 * run);
    s.albedo = mix(metal, ice, frost);
    s.roughness = mix(0.28 + 0.2 * run, 0.72 - 0.25 * step(0.80, small), frost);
    s.metallic = 0.7 * (1.0 - frost);
    s.normal = emboss(emboss(t.n, t.q, 0.05, 0.16 * frost, t.px), t.q, 0.012, 0.22 * frost, t.px);
    s.normal = normalize(s.normal + 0.12 * frost * (crystals - s.normal * dot(crystals, s.normal)));
    return s;
}

// Steel the exhaust has burned: blue-black scale, scoured gray where the jet lands, wet.
fn scorched(t: Spot) -> Surface {
    var s: Surface;
    let large = layer(t.q, 0.45, t.px);
    let middle = layer(t.q, 0.08, t.px);
    let small = layer(t.q, 0.015, t.px);
    let hit = exp(-dot(t.p - vec3f(0.35, 1.7, 0.0), t.p - vec3f(0.35, 1.7, 0.0)) * 0.9);
    let scour = clamp(hit * 1.2 + 0.5 * (middle - 0.5), 0.0, 1.0);
    let flake = smoothstep(0.56, 0.62, 0.5 * large + 0.3 * middle + 0.2 * small);
    var c = mix(vec3f(0.050, 0.047, 0.052), vec3f(0.115, 0.060, 0.036), flake);
    c = mix(c, vec3f(0.10, 0.115, 0.16), smoothstep(0.55, 0.75, large) * 0.6);
    c = mix(c, vec3f(0.155, 0.140, 0.128), scour * 0.7);
    s.albedo = c * (0.7 + 0.6 * small);
    s.roughness = 0.62 - 0.22 * scour + 0.2 * flake;
    s.metallic = 0.45 + 0.3 * scour;
    s.normal = emboss(emboss(t.n, t.q, 0.05, 0.08, t.px), t.q, 0.010, 0.20, t.px);
    // Cooling water leaves a film on the elbow.
    let film = smoothstep(2.4, 1.0, length(t.p - vec3f(0.9, 0.9, 0.0)) - 0.6 * (large - 0.5));
    s.roughness = mix(s.roughness, 0.22, film * 0.7);
    s.wet = 0.18 * film;
    return s;
}

fn galvanized(t: Spot, worn: f32) -> Surface {
    var s: Surface;
    let large = layer(t.q, 0.6, t.px);
    let spangle = layer(t.q, 0.016, t.px);
    let small = layer(t.q, 0.05, t.px);
    let run = layer(vec3f(t.q.x, t.q.y * 0.06, t.q.z), 0.02, t.px);
    let bare = smoothstep(0.72, 0.80, 0.5 * large + 0.3 * small + 0.2 * run + 0.10 * worn);
    s.albedo = mix(vec3f(0.40, 0.41, 0.42) * (0.60 + 0.45 * large) * (0.85 + 0.3 * spangle), vec3f(0.17, 0.085, 0.045), bare);
    s.roughness = 0.42 + 0.20 * spangle + 0.12 * large + 0.3 * bare;
    s.metallic = 0.70 * (1.0 - bare);
    s.normal = t.n;
    return s;
}

// How black the exhaust has burned the concrete, 0 to 1.
fn scorch(p: vec3f, cloud: f32) -> f32 {
    let along = smoothstep(-2.2, 0.0, p.x) * (1.0 - smoothstep(9.0, 26.0, p.x));
    let across = 1.0 - smoothstep(1.6, 4.6, abs(p.z));
    let height = 1.0 - smoothstep(0.6, 2.4, p.y);
    return clamp(along * across * height * (0.55 + 0.9 * cloud), 0.0, 1.0);
}

// Cast walls: the marks of the boards they were poured in, tie holes, stains, burnt faces.
fn concrete(t: Spot) -> Surface {
    var s: Surface;
    let along = select(t.p.x, t.p.z, abs(t.n.x) > abs(t.n.z));
    let side = smoothstep(0.5, 0.8, upright(t.n));
    let large = layer(t.p, 0.9, t.px);
    let middle = layer(t.p + 5.1, 0.17, t.px);
    let small = layer(t.p, 0.03, t.px);
    let grit = layer(t.p, 0.007, t.px);
    let run = layer(vec3f(t.p.x, t.p.y * 0.07, t.p.z), 0.055, t.px);
    var c = vec3f(0.300, 0.285, 0.260) * (0.66 + 0.34 * large + 0.20 * middle + 0.16 * small);
    // Boards 21 cm high, sheets 2.4 m long.
    let row = t.p.y / 0.21 + 0.3;
    let sheet = along / 2.4 + 0.37 * hash2(vec2i(i32(floor(row / 5.0)), 3), 9u);
    let to_row = 0.21 * (0.5 - abs(fract(row) - 0.5));
    let to_sheet = 2.4 * (0.5 - abs(fract(sheet) - 0.5));
    let seam = side * max(rule(to_row, 0.004, t.px) * (0.35 + 0.9 * middle), rule(to_sheet, 0.006, t.px));
    c *= 1.0 - side * 0.22 * (hash2(vec2i(i32(floor(row)), i32(floor(sheet))), 4u) - 0.5);
    c *= 1.0 - 0.62 * seam;
    let hole = vec2f(fract(along / 0.8) - 0.5, fract(t.p.y / 0.63 + 0.2) - 0.5) * vec2f(0.8, 0.63);
    c = mix(c, vec3f(0.05), side * (1.0 - smoothstep(0.012, 0.017, length(hole))) * seen(0.03, t.px) * 0.85);
    // Water and rust have run down from the top edge.
    c *= 1.0 - 0.55 * side * smoothstep(0.42, 0.80, run * 0.7 + large * 0.45);
    c = mix(c, vec3f(0.20, 0.105, 0.055), side * 0.4 * smoothstep(0.66, 0.86, run * 0.6 + middle * 0.5));
    // Where the face has broken away the stones in the concrete show.
    let broken = side * smoothstep(0.012, 0.03, abs(t.p.z) - 2.2) * (1.0 - step(2.42, abs(t.p.z))) * step(-2.0, t.p.x) * step(t.p.x, 16.2);
    c = mix(c, mix(vec3f(0.17, 0.15, 0.13), vec3f(0.36, 0.32, 0.27), smoothstep(0.45, 0.6, small)), broken);
    let burnt = scorch(t.p, middle);
    c = mix(c, vec3f(0.035, 0.030, 0.028), burnt * 0.75);
    let damp = clamp(1.4 * (1.0 - smoothstep(0.0, 0.5, t.p.y + 0.35 * (large - 0.5))) * step(-3.0, t.p.x) * step(abs(t.p.z), 5.0) * step(t.p.x, 18.0), 0.0, 1.0);
    s.albedo = c * (1.0 - 0.5 * damp);
    s.roughness = mix(0.86, 0.45, damp * 0.8) - 0.08 * grit;
    s.metallic = 0.0;
    s.normal = emboss(emboss(t.n, t.p, 0.03, 0.05 + 0.22 * broken, t.px), t.p, 0.007, 0.07, t.px);
    return s;
}

// The slab: 4.2 m panels, cracks, tar, patches, a painted line, puddles near the pit.
fn apron(t: Spot) -> Surface {
    var s: Surface;
    let p = t.p.xz;
    let q = vec3f(p.x, 0.0, p.y);
    let large = layer(q, 3.4, t.px);
    let middle = layer(q + 7.0, 0.80, t.px);
    let hand = layer(q, 0.23, t.px);
    let small = layer(q, 0.055, t.px);
    let grit = layer(q, 0.009, t.px);
    let grid = p / vec2f(4.2, 3.7) + vec2f(0.29, 0.22);
    let panel = vec2i(floor(grid));
    let edge = (0.5 - abs(fract(grid) - 0.5)) * vec2f(4.2, 3.7);
    let to_joint = min(edge.x, edge.y);
    let own = hash2(panel, 5u);
    var c = vec3f(0.250, 0.236, 0.214) * (0.62 + 0.42 * own) * (0.56 + 0.34 * large + 0.24 * middle + 0.26 * hand + 0.18 * small);
    // A sawn patch of newer concrete in some panels.
    let patch_at = fract(grid) - vec2f(0.30 + 0.4 * hash2(panel, 6u), 0.30 + 0.4 * hash2(panel, 7u));
    let in_patch = 0.17 - max(abs(patch_at.x), abs(patch_at.y) * 1.3);
    let patched = step(0.72, own) * step(0.0, in_patch);
    c = mix(c, c * vec3f(0.60, 0.61, 0.64), patched);
    // Cracks follow the level lines of slow noise, and wander.
    let bed = layer(q + vec3f(31.0, 0.0, 11.0), 1.7, t.px);
    let wander = 0.70 * bed + 0.22 * middle + 0.08 * hand;
    let crack = rule(abs(wander - 0.5) * 2.4, 0.0035 + 0.005 * small, t.px) * step(0.35, own) * smoothstep(0.35, 0.55, large);
    let joint = rule(to_joint + 0.008 * (small - 0.5), 0.011, t.px);
    c = mix(c, vec3f(0.022, 0.020, 0.019), max(joint, crack * 0.9));
    c = mix(c, c * 0.62, 0.8 * smoothstep(0.16, 0.0, to_joint + 0.10 * (hand - 0.5)));
    // Oil, tire rubber, old spills.
    c *= 1.0 - 0.55 * smoothstep(0.58, 0.78, 0.5 * large + 0.3 * middle + 0.2 * hand);
    let ring = max(abs(p.x - 7.5) - 11.5, abs(p.y) - 3.55);
    let line = rule(abs(ring), 0.05, t.px) * smoothstep(0.40, 0.56, 0.45 * small + 0.35 * hand + 0.20 * middle);
    c = mix(c, vec3f(0.42, 0.27, 0.05) * (0.7 + 0.3 * small), line * 0.8);
    c = mix(c, vec3f(0.040, 0.035, 0.032), scorch(q, middle) * 0.72);

    // Water runs off the elbow, spreads in thin sheets, and stands where the slab has settled.
    let reach = length(vec2f((p.x - 4.5) * 0.55, p.y - 2.5));
    let near = 1.0 - smoothstep(7.0, 17.5, reach + 6.0 * (large - 0.5));
    let low = 0.30 * large + 0.26 * bed + 0.22 * middle + 0.14 * hand + 0.08 * small + 0.07 * (1.0 - smoothstep(0.0, 0.5, to_joint));
    let trench = 1.0 - smoothstep(-0.05, -0.02, t.p.y);
    let level = mix(0.86, 0.475, near) - 0.08 * trench - 0.8 * smoothstep(-0.215, -0.235, t.p.y);
    let puddle = smoothstep(level - 0.006, level + 0.020, low);
    let damp = clamp(max(near, trench) * smoothstep(level - 0.20, level - 0.03, low), 0.0, 1.0);
    c *= 1.0 - 0.58 * max(damp, puddle);
    // Sand blown in from the desert lies along the edges.
    let border = min(min(p.x + 18.0, 24.0 - p.x), min(p.y + 15.0, 22.0 - p.y));
    let sand = clamp(1.0 - smoothstep(0.0, 3.0, border + 4.0 * (middle - 0.5) + 3.0 * (large - 0.55) + 1.5 * (hand - 0.5)), 0.0, 1.0) * (1.0 - trench);
    c = mix(c, vec3f(0.225, 0.175, 0.122) * (0.7 + 0.4 * small + 0.2 * grit), sand * 0.92 * (1.0 - puddle));
    s.albedo = c;
    s.roughness = mix(mix(0.86 - 0.10 * grit, 0.30 + 0.22 * hand, damp), 0.05, puddle);
    s.metallic = 0.0;
    let worn = emboss(emboss(t.n, q, 0.055, 0.05, t.px), q, 0.009, 0.10 * (1.0 - 0.6 * damp), t.px);
    s.normal = normalize(mix(worn, vec3f(0.0, 1.0, 0.0), puddle * step(0.5, t.n.y)));
    s.wet = max(puddle, damp * 0.30);
    return s;
}

// The road's middle line, the same as `road` in helio-shape/src/desert.rs.
fn road_z(x: f32) -> f32 { return -8.0 - 9.0 * sin((x + 18.0) * 0.022); }

fn ground(t: Spot) -> Surface {
    var s: Surface;
    let p = vec3f(t.p.x, 0.0, t.p.z);
    let region = layer(p, 90.0, t.px);
    let large = layer(p, 11.0, t.px);
    let middle = layer(p, 1.7, t.px);
    let small = layer(p, 0.22, t.px);
    let pebble = layer(p, 0.035, t.px);
    let grit = layer(p, 0.010, t.px);
    let outside = max(max(-18.0 - p.x, p.x - 24.0), max(-15.0 - p.z, p.z - 22.0));
    let gravel = clamp(1.0 - smoothstep(2.0, 16.0, outside + 9.0 * (middle - 0.5) + 6.0 * (large - 0.5)), 0.0, 1.0);
    var c = mix(vec3f(0.190, 0.140, 0.098), vec3f(0.255, 0.205, 0.150), 0.55 * large + 0.45 * region);
    c *= 0.72 + 0.34 * middle + 0.22 * small;
    let stones = mix(vec3f(0.12, 0.105, 0.095), vec3f(0.30, 0.27, 0.235), smoothstep(0.35, 0.7, pebble)) * (0.7 + 0.5 * grit);
    c = mix(c, stones, gravel * 0.8);
    c = mix(c, stones * 0.95, 0.5 * smoothstep(0.55, 0.75, middle) * (1.0 - gravel));
    // Two smooth ruts and a stony crown.
    let off = abs(p.z - road_z(p.x));
    let road = step(p.x, -17.0) * (1.0 - smoothstep(2.6, 3.8, off + 0.9 * (middle - 0.5)));
    let rut = road * (1.0 - smoothstep(0.22, 0.42, abs(off - 0.88) + 0.1 * (small - 0.5)));
    c = mix(c, vec3f(0.275, 0.225, 0.168) * (0.8 + 0.3 * middle), road * 0.75);
    c = mix(c, vec3f(0.20, 0.155, 0.112), rut * 0.6);
    // Swept and blackened by the exhaust beyond the trench.
    let aside = p.z / (2.6 + 0.24 * max(p.x - 18.0, 0.0));
    let fan = exp(-aside * aside) * smoothstep(17.0, 20.0, p.x) * (1.0 - smoothstep(28.0, 62.0, p.x));
    let ray = layer(vec3f(p.z / max(p.x - 6.0, 4.0) * 40.0, 0.0, p.x * 0.05), 1.0, t.px * 2.0);
    c = mix(c, vec3f(0.055, 0.047, 0.042), clamp(fan * (0.35 + 0.8 * ray), 0.0, 1.0) * 0.85);
    s.albedo = c;
    s.roughness = 0.93 - 0.12 * rut;
    s.metallic = 0.0;
    let bump = 0.10 + 0.25 * gravel;
    s.normal = emboss(emboss(emboss(t.n, p, 0.22, 0.12 * (1.0 - rut), t.px), p, 0.035, bump, t.px), p, 0.010, bump * 0.7, t.px);
    s.wet = 0.0;
    return s;
}

fn wood(t: Spot) -> Surface {
    var s: Surface;
    let grain = layer(vec3f(t.uv.x, t.uv.y * 0.03, t.chance * 9.0), 0.004, t.px);
    let band = layer(vec3f(t.uv.x, t.uv.y * 0.06, t.chance * 5.0), 0.03, t.px);
    let large = layer(t.q, 0.5, t.px);
    s.albedo = mix(vec3f(0.115, 0.085, 0.060), vec3f(0.235, 0.200, 0.160), 0.5 * grain + 0.5 * band) * (0.65 + 0.6 * large) * (0.75 + 0.5 * t.chance);
    s.roughness = 0.85;
    s.normal = t.n;
    return s;
}

// uv runs from -1 to 1 across the dial.
fn dial(t: Spot) -> Surface {
    var s: Surface;
    let r = length(t.uv);
    let a = atan2(t.uv.y, t.uv.x) / (6.283185) + 1.0;
    let turn = fract(a + 0.375);          // 0 at the lower right, 1 at the lower left of the scale
    let fine = abs(fract(a * 40.0 + 0.5) - 0.5) / 40.0 * 6.283185 * r;
    let coarse = abs(fract(a * 8.0 + 0.5) - 0.5) / 8.0 * 6.283185 * r;
    let on = step(0.25, turn);
    let mark = max(step(fine, 0.012) * step(0.78, r), step(coarse, 0.028) * step(0.66, r)) * step(r, 0.90) * on;
    let red = step(0.80, r) * step(r, 0.86) * step(turn, 0.42) * on;
    let clear = seen(0.06, t.uv_px);
    s.albedo = mix(vec3f(0.62, 0.60, 0.52), vec3f(0.45, 0.04, 0.03), red);
    s.albedo = mix(s.albedo, vec3f(0.02), mark * clear + 0.12 * (1.0 - clear));
    s.albedo *= 1.0 - step(r, 0.10) * 0.95;
    s.roughness = 0.16;
    s.normal = t.n;
    return s;
}

fn plain(albedo: vec3f, roughness: f32, metallic: f32, n: vec3f) -> Surface {
    return Surface(albedo, roughness, metallic, n, 0.0, 0.0);
}

// What burns with the stand's lamps, in thousands of cd/m².
fn glow(color: vec3f, thousands: f32, n: vec3f) -> Surface {
    return Surface(color, 0.2, 0.0, n, 1000.0 * thousands * frame.floodlights, 0.0);
}

fn foliage(t: Spot) -> Surface {
    let dry = layer(t.q, 0.6, t.px);
    let c = mix(vec3f(0.075, 0.085, 0.040), vec3f(0.150, 0.130, 0.070), dry) * (0.6 + 0.8 * t.chance);
    return plain(c, 0.75, 0.0, t.n);
}

fn hill(t: Spot) -> Surface {
    let c = vec3f(0.115, 0.090, 0.070) * (0.6 + 0.8 * layer(t.p, 260.0, t.px));
    return plain(c, 1.0, 0.0, t.n);
}

fn stone(t: Spot) -> Surface {
    let c = mix(vec3f(0.13, 0.11, 0.095), vec3f(0.29, 0.25, 0.20), t.chance) * (0.65 + 0.6 * layer(t.q, 0.05, t.px));
    return plain(mix(c, vec3f(0.22, 0.175, 0.125), 0.4 * clamp(t.n.y, 0.0, 1.0)), 0.9, 0.0, emboss(t.n, t.q, 0.03, 0.2, t.px));
}

// The color of a filament at 2,850 K. A bulb's glass glows at 60,000 candela per square meter.
const TUNGSTEN = vec3f(1.0, 0.454, 0.126);

fn evaluate_material(id: u32, seed: u32, position: vec3f, uv: vec2f, normal: vec3f) -> Surface {
    // Measured here because the branches below are not uniform control flow.
    let px = max(length(dpdx(position)), length(dpdy(position))) + 1e-5;
    let uv_px = max(length(dpdx(uv)), length(dpdy(uv))) + 1e-5;
    let h = hash_u(seed + 77u);
    let chance = f32(h >> 8u) / 16777216.0;
    let moved = position + vec3f(f32(h & 63u), f32((h >> 6u) & 63u), f32((h >> 12u) & 63u)) * 1.37;
    let t = Spot(position, moved, uv, normal, px, uv_px, chance);
    switch id {
        case 0u: { return concrete(t); }
        case 1u: { return ground(t); }
        case 2u: { return painted(t, mix(vec3f(0.27, 0.29, 0.285), vec3f(0.41, 0.39, 0.35), chance), 0.30 + 0.5 * chance); }
        case 3u: { return steel(t); }
        case 4u: { return rusty(t); }
        case 5u: { return heated_nickel(t); }
        case 6u: { return frosted(t); }
        case 7u: { return plain(mix(vec3f(0.62, 0.33, 0.20), vec3f(0.26, 0.15, 0.10), layer(t.q, 0.06, px)), 0.38, 0.95, normal); }
        case 8u: { return plain(vec3f(0.026, 0.025, 0.024) * (0.7 + 0.9 * layer(t.q, 0.2, px)), 0.62, 0.0, normal); }
        case 9u: { return glow(TUNGSTEN, 110.0, normal); }
        case 10u: { return galvanized(t, 0.9); }
        case 11u: { return painted(t, vec3f(0.40, 0.275, 0.085), 0.75); }
        case 12u, 14u: { return painted(t, vec3f(0.54, 0.53, 0.48), 0.10 + 0.35 * chance); }
        case 13u: { return apron(t); }
        case 15u: { return painted(t, vec3f(0.31, 0.050, 0.034), 0.60); }
        case 16u: { return painted(t, vec3f(0.115, 0.125, 0.075), 0.40); }
        case 17u: { return scorched(t); }
        case 18u: { return galvanized(t, 0.0); }
        case 19u: { return glow(vec3f(1.0, 0.045, 0.02), 1.6, normal); }
        case 20u: { return glow(vec3f(1.0, 0.42, 0.06), 0.5, normal); }
        case 21u: { return glow(0.05 * TUNGSTEN * (0.5 + 0.7 * layer(t.q, 0.3, px)), 0.045, normal); }
        case 22u: { return plain(vec3f(0.018, 0.022, 0.022), 0.07, 0.0, normal); }
        case 23u: { return stone(t); }
        case 24u: { return foliage(t); }
        case 25u: { return wood(t); }
        case 26u: { return hill(t); }
        case 27u: { return dial(t); }
        case 28u: { return painted(t, mix(vec3f(0.150, 0.085, 0.058), vec3f(0.115, 0.080, 0.062), chance), 0.75); }
        case 29u: { return painted(t, vec3f(0.165, 0.092, 0.070), 0.90); }
        case 30u: { return glow(0.7 * TUNGSTEN, 4.0, normal); }
        case 31u: { return plain(vec3f(1.0), 1.0, 0.0, normal); }
        default: { return plain(vec3f(0.5), 0.6, 0.0, normal); }
    }
}
