// Light bounced once off the stand and the ground, from the grid that src/passes/bounce.rs fills.
// The including shader declares `bounce_r`, `bounce_g` and `bounce_b`, one color each:
// mean light, then its direction.

const BOUNCE_LOW: vec3f = vec3f(-13.0, 0.3, -11.0);
const BOUNCE_HIGH: vec3f = vec3f(25.0, 19.3, 11.0);
const BOUNCE_GRID: vec3f = vec3f(20.0, 10.0, 12.0);

// Illuminance on a surface at `p` facing `n`, times exposure.
fn bounced(p: vec3f, n: vec3f) -> vec3f {
    let t = (p + n * 0.6 - BOUNCE_LOW) / (BOUNCE_HIGH - BOUNCE_LOW);
    let beyond = max(abs(t - 0.5) - 0.5, vec3f(0.0)) * (BOUNCE_HIGH - BOUNCE_LOW);
    let fade = 1.0 / (1.0 + dot(beyond, beyond) * 0.02);
    let uvw = (clamp(t, vec3f(0.0), vec3f(1.0)) * (BOUNCE_GRID - 1.0) + 0.5) / BOUNCE_GRID;
    let basis = vec4f(0.886227, 1.023328 * n);
    let r = dot(textureSampleLevel(bounce_r, linear_clamp, uvw, 0.0), basis);
    let g = dot(textureSampleLevel(bounce_g, linear_clamp, uvw, 0.0), basis);
    let b = dot(textureSampleLevel(bounce_b, linear_clamp, uvw, 0.0), basis);
    return max(vec3f(r, g, b), vec3f(0.0)) * fade;
}
