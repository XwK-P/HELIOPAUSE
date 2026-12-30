// Draws every solid surface into: color and glow, normal and gloss, depth.
//!include frame
//!include materials

struct Vary {
    @builtin(position) position: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
    @location(3) @interpolate(flat) ids: vec2u,
    @location(4) @interpolate(flat) share: f32,  // of a pixel's color that is this thing's own
    @location(5) @interpolate(flat) slight: u32, // 1 for a wire a pixel or two wide
}

@vertex
fn gbuffer_vs(
    @location(0) position: vec3f, @location(1) normal: vec3f, @location(2) uv: vec2f, @location(3) ids: vec2u, @location(4) wire: f32,
) -> Vary {
    // A wire thinner than a pixel would break into dashes. It is drawn a pixel wide, and darker by as much.
    let least = select(0.0, 0.55 * frame.pixel_angle * distance(position, frame.camera), wire > 0.0);
    let shown = position + normal * max(least - wire, 0.0);
    let slight = u32(wire > 0.0 && wire < 2.5 * least);
    let share = select(1.0, min(wire / max(least, 1e-6), 1.0), wire > 0.0);
    return Vary(frame.view_proj * vec4f(shown, 1.0), position, normal, uv, ids, share, slight);
}

struct Gbuffer {
    @location(0) albedo: vec4f,   // square root of color; glow
    @location(1) shading: vec4f,  // octahedral normal, roughness (below 0: a wire a pixel or two wide), metallic + 2 * wetness (in steps of 1/64)
}

fn oct_encode(n: vec3f) -> vec2f {
    let p = n.xy / (abs(n.x) + abs(n.y) + abs(n.z));
    if n.z >= 0.0 { return p; }
    return (1.0 - abs(p.yx)) * select(vec2f(-1.0), vec2f(1.0), p >= vec2f(0.0));
}

fn seen_surface(v: Vary) -> Gbuffer {
    var n = normalize(v.normal);
    if dot(n, frame.camera - v.world) < 0.0 && frame.mirror < 0.5 { n = -n; }
    let s = evaluate_material(v.ids.x, v.ids.y, v.world, v.uv, n);
    // Along a wire this thin, pixels would catch its lit side and its dark side by turns. Its light is averaged over
    // what faces the camera instead.
    let slight = v.slight == 1u && frame.mirror < 0.5;
    let normal = select(s.normal, normalize(frame.camera - v.world), slight);
    let packed = clamp(s.metallic, 0.0, 1.0) + 2.0 * round(clamp(s.wet, 0.0, 1.0) * 63.0);
    return Gbuffer(vec4f(sqrt(s.albedo * v.share), log2(1.0 + s.emission) / GLOW_STEPS), vec4f(oct_encode(normal), select(s.roughness, -1.0, slight), packed));
}

@fragment
fn gbuffer_fs(v: Vary) -> Gbuffer { return seen_surface(v); }

// For the camera below the ground, which must not see what lies under it. Only here may a surface leave out pixels: a
// card can't know what such a one hides, and works out all that lies behind it as well.
@fragment
fn gbuffer_mirrored_fs(v: Vary) -> Gbuffer {
    if v.world.y < 0.02 { discard; }
    return seen_surface(v);
}
