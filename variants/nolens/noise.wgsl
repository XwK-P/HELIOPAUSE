// Hashes and noise from integers, so every graphics card gives the same pattern.

fn hash_u(x: u32) -> u32 {
    var v = x * 747796405u + 2891336453u;
    v = ((v >> ((v >> 28u) + 4u)) ^ v) * 277803737u;
    return (v >> 22u) ^ v;
}

fn hash3(p: vec3i) -> f32 {
    let h = hash_u(bitcast<u32>(p.x) + hash_u(bitcast<u32>(p.y) + hash_u(bitcast<u32>(p.z))));
    return f32(h) / 4294967295.0;
}

fn hash2(p: vec2i, seed: u32) -> f32 {
    let h = hash_u(bitcast<u32>(p.x) + hash_u(bitcast<u32>(p.y) + hash_u(seed)));
    return f32(h) / 4294967295.0;
}

fn noise2(p: vec2f, seed: u32) -> f32 {
    let i = vec2i(floor(p));
    let f = fract(p);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    return mix(
        mix(hash2(i, seed), hash2(i + vec2i(1, 0), seed), u.x),
        mix(hash2(i + vec2i(0, 1), seed), hash2(i + vec2i(1, 1), seed), u.x), u.y);
}

fn noise3(p: vec3f) -> f32 {
    let i = vec3i(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(mix(hash3(i), hash3(i + vec3i(1, 0, 0)), u.x), mix(hash3(i + vec3i(0, 1, 0)), hash3(i + vec3i(1, 1, 0)), u.x), u.y);
    let b = mix(mix(hash3(i + vec3i(0, 0, 1)), hash3(i + vec3i(1, 0, 1)), u.x), mix(hash3(i + vec3i(0, 1, 1)), hash3(i + vec3i(1, 1, 1)), u.x), u.y);
    return mix(a, b, u.z);
}

fn fbm2(p: vec2f, octaves: i32, seed: u32) -> f32 {
    var sum = 0.0;
    var amp = 0.5;
    var q = p;
    for (var i = 0; i < octaves; i++) {
        sum += amp * noise2(q, seed + u32(i));
        q = mat2x2f(1.6, 1.2, -1.2, 1.6) * q + vec2f(17.3, 9.1);
        amp *= 0.5;
    }
    return sum / (1.0 - pow(0.5, f32(octaves)));
}

fn fbm3(p: vec3f, octaves: i32) -> f32 {
    var sum = 0.0;
    var amp = 0.5;
    var q = p;
    for (var i = 0; i < octaves; i++) {
        sum += amp * noise3(q);
        q = q * 2.03 + vec3f(17.3, 9.1, 5.7);
        amp *= 0.5;
    }
    return sum / (1.0 - pow(0.5, f32(octaves)));
}
