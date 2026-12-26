// The night sky and distant ground glow, candela per square meter.
//!include noise

fn sky_luminance(dir: vec3f) -> vec3f {
    let up = max(dir.y, 0.0);
    // Airglow and starlight, with the last of a small town's light low on one side.
    var c = vec3f(0.00035, 0.00055, 0.0010) * (1.0 + 2.0 * exp(-up * 6.0));
    let town = max(dot(normalize(dir.xz + vec2f(1e-5)), normalize(vec2f(0.8, -0.6))), 0.0);
    c += vec3f(0.010, 0.006, 0.003) * pow(town, 6.0) * exp(-up * 14.0);
    if dir.y > 0.0 {
        // One star per cell of a cube around the camera, at most.
        let a = abs(dir);
        let m = max(a.x, max(a.y, a.z));
        let q = dir / m * 90.0;
        let cell = vec3i(round(q));
        let h = hash3(cell);
        if h > 0.93 {
            let offset = vec3f(hash3(cell + 77), hash3(cell + 131), hash3(cell + 211)) - 0.5;
            let r = length(q - vec3f(cell) - offset * 0.6);
            let bright = pow(hash3(cell + 31), 9.0);
            let tint = mix(vec3f(1.0, 0.82, 0.62), vec3f(0.7, 0.82, 1.0), hash3(cell + 57));
            c += tint * bright * 0.5 * exp(-r * r * 110.0) * smoothstep(0.0, 0.12, dir.y);
        }
    }
    return c;
}
