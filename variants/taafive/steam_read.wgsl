// What every other pass may ask of the steam. Bound as group 2.
//!include steam_grid

@group(2) @binding(0) var<uniform> steam: Steam;
@group(2) @binding(1) var steam_shade: texture_3d<f32>;   // share of light from each of four parts of the fire
@group(2) @binding(2) var steam_veil: texture_3d<f32>;    // the cloud's own brightness times its cover, with mips

// Share of emitter `i`'s light that gets through the steam to `p`.
fn steam_shadow(i: u32, p: vec3f) -> f32 {
    let part = fire_part(i);
    var uv = grid_uv(p);
    if any(uv < vec3f(0.0)) || any(uv > vec3f(1.0)) {
        // Beyond the box nothing more stands in the way: the shade is that of where the light leaves it.
        let from_fire = steam.clusters[part].xyz;
        let way = p - from_fire;
        let wall = select(box_low(), box_high(), way > vec3f(0.0));
        let share = (wall - from_fire) / select(way, vec3f(1e-6), abs(way) < vec3f(1e-6));
        uv = clamp(grid_uv(from_fire + way * clamp(min(share.x, min(share.y, share.z)), 0.0, 1.0)), vec3f(0.0), vec3f(1.0));
    }
    return textureSampleLevel(steam_shade, linear_clamp, uv, 0.0)[part];
}

// The same for all four parts of the fire, `fire_part` by `fire_part`.
fn steam_shadows(p: vec3f) -> vec4f {
    let uv = grid_uv(p);
    if all(uv >= vec3f(0.0)) && all(uv <= vec3f(1.0)) { return textureSampleLevel(steam_shade, linear_clamp, uv, 0.0); }
    return vec4f(steam_shadow(0u, p), steam_shadow(4u, p), steam_shadow(8u, p), steam_shadow(9u, p));
}

// Light that the glowing cloud throws on a surface at `p` facing `n`, lux.
fn steam_ambient(p: vec3f, n: vec3f) -> vec3f {
    if steam.level <= 0.0 && steam.clusters[0].w <= 0.0 && frame.lamp_count == 0u { return vec3f(0.0); }
    let heart = steam.exit + vec3f(7.0, 4.0, 0.0) - p;
    let dir = normalize(n + 0.8 * heart / (length(heart) + 1.0));
    var light = vec3f(0.0);
    var open = 1.0;
    var d = 0.8;
    for (var k = 0; k < 6; k++) {
        let q = p + n * 0.3 + dir * d;
        let uv = grid_uv(q);
        if any(uv.xz < vec2f(0.0)) || any(uv.xz > vec2f(1.0)) || uv.y > 1.0 { d *= 1.9; continue; }
        let size = dot(cell_size(q), vec3f(2.0 / 3.0));
        let s = textureSampleLevel(steam_veil, linear_clamp, uv, log2(max(d * 1.1 / size, 1.0)));
        light += open * s.rgb;
        open *= 1.0 - s.a;
        d *= 1.9;
    }
    return light * PI * max(dot(n, dir), 0.0) * frame.steam_lit / max(frame.exposure, 1e-9);
}

// Distance along a ray to the fire's middle: what is nearer goes in front of the flame, the rest behind it.
fn fire_split(origin: vec3f, dir: vec3f) -> f32 {
    let t = -origin.z / dir.z;
    if abs(dir.z) > 1e-4 && t > 0.0 { return t; }
    let start_at = vec2f(origin.y - steam.exit.y, origin.z);
    return max(-dot(start_at, dir.yz) / max(dot(dir.yz, dir.yz), 1e-6), 0.0);
}
