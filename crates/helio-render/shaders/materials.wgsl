// The material library: what each `MaterialId` of helio-shape looks like.
//!include noise

struct Surface {
    albedo: vec3f,
    roughness: f32,
    metallic: f32,
    normal: vec3f,
    emission: f32,      // how brightly the material glows, candela per square meter in thousands
    wet: f32,           // share covered by standing water
}

fn evaluate_material(id: u32, seed: u32, position: vec3f, uv: vec2f, normal: vec3f) -> Surface {
    var s: Surface;
    s.normal = normal;
    s.metallic = 0.0;
    s.emission = 0.0;
    s.wet = 0.0;
    let grime = fbm2(uv * 1.3 + f32(seed) * 7.1, 4, seed);
    switch id {
        case 0u: { let w = smoothstep(0.45, 0.6, fbm2(position.xz * 0.35, 4, 5u)); s.albedo = vec3f(0.32, 0.31, 0.29) * (0.7 + 0.5 * grime) * mix(1.0, 0.45, w); s.roughness = mix(0.7, 0.12, w); s.wet = w; s.normal = normalize(normal + vec3f(noise2(position.xz * 9.0, 8u) - 0.5, 0.0, noise2(position.xz * 9.0, 9u) - 0.5) * 0.03); }
        case 1u: { s.albedo = vec3f(0.17, 0.14, 0.11) * (0.6 + 0.8 * fbm2(position.xz * 0.6, 5, 3u)); s.roughness = 0.95; }
        case 2u: { s.albedo = vec3f(0.42, 0.43, 0.42) * (0.75 + 0.4 * grime); s.roughness = 0.5; }
        case 3u: { s.albedo = vec3f(0.55, 0.54, 0.52); s.roughness = 0.35; s.metallic = 1.0; }
        case 4u: { s.albedo = vec3f(0.20, 0.10, 0.06); s.roughness = 0.8; s.metallic = 0.3; }
        case 5u: { s.albedo = vec3f(0.58, 0.55, 0.50); s.roughness = 0.38; s.metallic = 1.0; }
        case 6u: { s.albedo = vec3f(0.80, 0.83, 0.86); s.roughness = 0.75; }
        case 7u: { s.albedo = vec3f(0.80, 0.45, 0.30); s.roughness = 0.35; s.metallic = 1.0; }
        case 8u: { s.albedo = vec3f(0.03); s.roughness = 0.8; }
        case 9u: { s.albedo = vec3f(0.9); s.roughness = 0.2; s.emission = 60.0; }
        case 10u: { s.albedo = vec3f(0.35); s.roughness = 0.5; s.metallic = 0.8; }
        case 11u: { s.albedo = vec3f(0.70, 0.42, 0.04) * (0.8 + 0.3 * grime); s.roughness = 0.5; }
        default: { s.albedo = vec3f(0.8); s.roughness = 0.6; }
    }
    return s;
}
