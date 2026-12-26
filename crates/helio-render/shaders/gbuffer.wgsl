// Draws every solid surface into: color and glow, normal and gloss, depth.
//!include frame
//!include materials

struct Vary {
    @builtin(position) position: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
    @location(3) @interpolate(flat) ids: vec2u,
}

@vertex
fn gbuffer_vs(@location(0) position: vec3f, @location(1) normal: vec3f, @location(2) uv: vec2f, @location(3) ids: vec2u) -> Vary {
    return Vary(frame.view_proj * vec4f(position, 1.0), position, normal, uv, ids);
}

struct Gbuffer {
    @location(0) albedo: vec4f,   // square root of color; glow
    @location(1) shading: vec4f,  // octahedral normal, roughness, metallic + 2 * wetness (in steps of 1/64)
}

fn oct_encode(n: vec3f) -> vec2f {
    let p = n.xy / (abs(n.x) + abs(n.y) + abs(n.z));
    if n.z >= 0.0 { return p; }
    return (1.0 - abs(p.yx)) * select(vec2f(-1.0), vec2f(1.0), p >= vec2f(0.0));
}

@fragment
fn gbuffer_fs(v: Vary, @builtin(front_facing) front: bool) -> Gbuffer {
    if frame.mirror > 0.5 && v.world.y < 0.02 { discard; }
    var n = normalize(v.normal);
    if dot(n, frame.camera - v.world) < 0.0 && frame.mirror < 0.5 { n = -n; }
    let s = evaluate_material(v.ids.x, v.ids.y, v.world, v.uv, n);
    let packed = clamp(s.metallic, 0.0, 1.0) + 2.0 * round(clamp(s.wet, 0.0, 1.0) * 63.0);
    return Gbuffer(vec4f(sqrt(s.albedo), log2(1.0 + s.emission) / 16.0), vec4f(oct_encode(s.normal), s.roughness, packed));
}
