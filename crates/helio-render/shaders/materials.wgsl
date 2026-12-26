// The material library: what each `MaterialId` of helio-shape looks like.
// Call `evaluate_material` from uniform control flow in a fragment shader: it measures the size
// of the pixel on the surface, and drops detail that is finer than that.
//!include noise

struct Surface {
    albedo: vec3f,
    roughness: f32,
    metallic: f32,
    normal: vec3f,
    emission: f32,      // how brightly the material glows, candela per square meter in thousands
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

fn corner(i: vec3i) -> f32 {
    let h = bitcast<vec3u>(i) * vec3u(0x8da6b343u, 0xd8163841u, 0xcb1ab31fu);
    return f32(hash_u(h.x ^ h.y ^ h.z) >> 8u) / 16777216.0;
}

// Smooth noise 0 to 1 with a bump per unit, and its slope in yzw.
fn bumps(p: vec3f) -> vec4f {
    let i = vec3i(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let du = 6.0 * f * (1.0 - f);
    let a = corner(i);
    let b = corner(i + vec3i(1, 0, 0));
    let c = corner(i + vec3i(0, 1, 0));
    let d = corner(i + vec3i(1, 1, 0));
    let e = corner(i + vec3i(0, 0, 1));
    let g = corner(i + vec3i(1, 0, 1));
    let h = corner(i + vec3i(0, 1, 1));
    let k = corner(i + vec3i(1, 1, 1));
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
    let dark = mix(vec3f(0.060, 0.034, 0.024), vec3f(0.150, 0.066, 0.030), a);
    return mix(dark, vec3f(0.300, 0.125, 0.040), b * b * 0.8);
}

// Paint over primer over steel: chipped, streaked with rust below the chips, dusty on top.
fn painted(t: Spot, color: vec3f, wear: f32) -> Surface {
    var s: Surface;
    let large = layer(t.q, 1.1, t.px);
    let middle = layer(t.q, 0.21, t.px);
    let small = layer(t.q + 3.7, 0.035, t.px);
    let grit = layer(t.q, 0.006, t.px);
    let field = 0.30 * large + 0.26 * middle + 0.32 * small + 0.12 * grit;
    let corner_wear = (1.0 - smoothstep(0.0, 0.007, min(t.uv.x, t.uv.y))) * seen(0.014, t.px) * 0.10;
    let bare = smoothstep(0.012, 0.0, 0.71 - 0.13 * wear - corner_wear - field);
    let primed = smoothstep(0.012, 0.0, 0.69 - 0.13 * wear - corner_wear - field);
    // Rust that has run down from chips a hand's breadth above.
    let side = upright(t.n);
    let above = layer(t.q + vec3f(0.0, 0.16, 0.0), 0.21, t.px);
    let run = layer(vec3f(t.q.x, t.q.y * 0.045, t.q.z), 0.017, t.px);
    let streak = side * smoothstep(0.50, 0.85, above * 0.75 + run * 0.35) * smoothstep(0.35, 0.75, run) * (0.25 + 0.75 * wear);
    let dust = clamp(t.n.y, 0.0, 1.0) * 0.45;
    var c = color * (0.72 + 0.42 * large) * (0.90 + 0.20 * middle);
    c = mix(c, vec3f(0.21, 0.17, 0.13), dust);
    c = mix(c, vec3f(0.205, 0.100, 0.045), streak * 0.75);
    c = mix(c, vec3f(0.22, 0.075, 0.045), primed);
    s.albedo = mix(c, rust_color(middle, small), bare);
    s.roughness = mix(0.42 + 0.22 * middle + 0.25 * dust, 0.88, max(bare, streak * 0.6));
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
    c = mix(c, vec3f(0.30, 0.27, 0.24), scour * 0.7);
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
    let seam = max(1.0 - smoothstep(0.004, 0.012, 0.21 * (0.5 - abs(fract(row) - 0.5))), 1.0 - smoothstep(0.004, 0.014, 2.4 * (0.5 - abs(fract(sheet) - 0.5)))) * seen(0.02, t.px) * side;
    c *= 1.0 - side * 0.16 * (hash2(vec2i(i32(floor(row)), i32(floor(sheet))), 4u) - 0.5);
    c *= 1.0 - 0.38 * seam * (0.4 + small);
    let hole = vec2f(fract(along / 0.8) - 0.5, fract(t.p.y / 0.63 + 0.2) - 0.5) * vec2f(0.8, 0.63);
    c = mix(c, vec3f(0.05), side * (1.0 - smoothstep(0.012, 0.017, length(hole))) * seen(0.03, t.px) * 0.85);
    // Water and rust have run down from the top edge.
    c *= 1.0 - 0.42 * side * smoothstep(0.45, 0.85, run * 0.7 + large * 0.45);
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

// The slab: 4.2 m panels, cracks, tar, patches, painted line, puddles near the pit.
fn apron(t: Spot) -> Surface {
    var s: Surface;
    let p = t.p.xz;
    let flat_p = vec3f(p.x, 0.0, p.y);
    let large = layer(flat_p, 2.6, t.px);
    let middle = layer(flat_p + 7.0, 0.55, t.px);
    let small = layer(flat_p, 0.06, t.px);
    let grit = layer(flat_p, 0.008, t.px);
    let grid = p / vec2f(4.2, 3.7) + vec2f(0.29, 0.22);
    let panel = vec2i(floor(grid));
    let edge = (0.5 - abs(fract(grid) - 0.5)) * vec2f(4.2, 3.7);
    let own = hash2(panel, 5u);
    var c = vec3f(0.262, 0.248, 0.226) * (0.70 + 0.30 * own) * (0.70 + 0.30 * large + 0.20 * middle + 0.18 * small);
    // A sawn patch of newer concrete in some panels.
    let patch_at = fract(grid) - vec2f(0.30 + 0.4 * hash2(panel, 6u), 0.30 + 0.4 * hash2(panel, 7u));
    let patched = step(0.72, own) * step(max(abs(patch_at.x), abs(patch_at.y) * 1.3), 0.17);
    c = mix(c, c * vec3f(0.62, 0.63, 0.66), patched);
    let bed = layer(flat_p + vec3f(31.0, 0.0, 11.0), 1.35, t.px);
    let crack_field = abs(0.62 * bed + 0.30 * middle + 0.08 * small - 0.5);
    let crack = (1.0 - smoothstep(0.002, 0.007, crack_field)) * step(0.35, own) * seen(0.03, t.px);
    let joint = 1.0 - smoothstep(0.009, 0.016, min(edge.x, edge.y) + 0.006 * (small - 0.5));
    c = mix(c, vec3f(0.030, 0.028, 0.026), max(joint * seen(0.03, t.px), crack * 0.8));
    // Oil, tire rubber, old spills.
    c *= 1.0 - 0.45 * smoothstep(0.60, 0.80, 0.6 * large + 0.4 * middle);
    let ring = max(abs(p.x - 7.5) - 11.5, abs(p.y) - 3.55);
    let line = (1.0 - smoothstep(0.05, 0.06, abs(ring))) * smoothstep(0.36, 0.52, 0.5 * small + 0.5 * middle);
    c = mix(c, vec3f(0.42, 0.27, 0.05) * (0.7 + 0.3 * small), line * 0.8);
    let burnt = scorch(vec3f(p.x, 0.0, p.y), middle);
    c = mix(c, vec3f(0.040, 0.035, 0.032), burnt * 0.72);

    // Water: deep where the slab has settled, near the elbow, and in the gutters of the trench.
    let reach = length(vec2f((p.x - 4.0) * 0.62, p.y - 1.5));
    let near = 1.0 - smoothstep(8.0, 19.0, reach + 5.0 * (large - 0.5));
    let low = 0.50 * large + 0.34 * bed + 0.16 * middle + 0.05 * (0.6 - min(min(edge.x, edge.y), 0.6));
    let trench = 1.0 - smoothstep(-0.05, -0.02, t.p.y);
    let level = mix(0.80, 0.50, near) - 0.10 * trench - 0.8 * smoothstep(-0.215, -0.235, t.p.y);
    let puddle = smoothstep(level - 0.012, level + 0.022, low);
    let damp = clamp(max(near * 0.95, trench) * smoothstep(level - 0.24, level - 0.04, low), 0.0, 1.0);
    c *= 1.0 - 0.55 * max(damp, puddle);
    // Sand blown in from the desert lies along the edges.
    let border = min(min(p.x + 18.0, 24.0 - p.x), min(p.y + 15.0, 22.0 - p.y));
    let sand = clamp(1.0 - smoothstep(0.0, 3.2, border + 3.5 * (middle - 0.55) + 1.5 * (large - 0.5)), 0.0, 1.0) * (1.0 - trench);
    c = mix(c, vec3f(0.235, 0.185, 0.130) * (0.8 + 0.4 * small), sand * 0.9 * (1.0 - puddle));
    s.albedo = c;
    s.roughness = mix(mix(0.84 - 0.10 * grit, 0.34 + 0.16 * small, damp), 0.05, puddle);
    s.metallic = 0.0;
    let rough_n = emboss(emboss(t.n, flat_p, 0.06, 0.05, t.px), flat_p, 0.010, 0.10 * (1.0 - 0.6 * damp), t.px);
    s.normal = normalize(mix(rough_n, vec3f(0.0, 1.0, 0.0), puddle * step(0.5, t.n.y)));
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
    let fan = exp(-pow(p.z / (2.6 + 0.24 * max(p.x - 18.0, 0.0)), 2.0)) * smoothstep(17.0, 20.0, p.x) * (1.0 - smoothstep(28.0, 62.0, p.x));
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

fn glow(color: vec3f, thousands: f32, n: vec3f) -> Surface {
    return Surface(color, 0.2, 0.0, n, thousands, 0.0);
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
        case 2u: { return painted(t, mix(vec3f(0.33, 0.35, 0.34), vec3f(0.47, 0.45, 0.41), chance), 0.35 + 0.4 * chance); }
        case 3u: { return steel(t); }
        case 4u: { return rusty(t); }
        case 5u: { return heated_nickel(t); }
        case 6u: { return frosted(t); }
        case 7u: { return plain(mix(vec3f(0.62, 0.33, 0.20), vec3f(0.26, 0.15, 0.10), layer(t.q, 0.06, px)), 0.38, 0.95, normal); }
        case 8u: { return plain(vec3f(0.026, 0.025, 0.024) * (0.7 + 0.9 * layer(t.q, 0.2, px)), 0.62, 0.0, normal); }
        case 9u: { return glow(vec3f(1.0, 0.72, 0.42), 9.0 + 260.0 * smoothstep(0.055, 0.0, abs(0.145 - uv.y)) * step(0.09, uv.y), normal); }
        case 10u: { return galvanized(t, 0.9); }
        case 11u: { return painted(t, vec3f(0.50, 0.31, 0.045), 0.5); }
        case 12u, 14u: { return painted(t, vec3f(0.56, 0.55, 0.50), 0.25 + 0.3 * chance); }
        case 13u: { return apron(t); }
        case 15u: { return painted(t, vec3f(0.36, 0.045, 0.030), 0.45); }
        case 16u: { return painted(t, vec3f(0.115, 0.125, 0.075), 0.40); }
        case 17u: { return scorched(t); }
        case 18u: { return galvanized(t, 0.0); }
        case 19u: { return glow(vec3f(1.0, 0.045, 0.02), 1.6, normal); }
        case 20u: { return glow(vec3f(1.0, 0.42, 0.06), 0.5, normal); }
        case 21u: { return glow(vec3f(0.80, 0.50, 0.24) * (0.5 + 0.7 * layer(t.q, 0.3, px)), 0.075, normal); }
        case 22u: { return plain(vec3f(0.018, 0.022, 0.022), 0.07, 0.0, normal); }
        case 23u: { return stone(t); }
        case 24u: { return foliage(t); }
        case 25u: { return wood(t); }
        case 26u: { return hill(t); }
        case 27u: { return dial(t); }
        case 28u: { return painted(t, vec3f(0.30, 0.095, 0.050), 0.55); }
        default: { return plain(vec3f(0.5), 0.6, 0.0, normal); }
    }
}
