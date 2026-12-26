// Light that clear night air sends toward the camera from the fire and the lamps.
// What a point of light gives to a whole stretch of air is worked out in one go, without noise.
// Samples only decide how much of it is in shadow.
// The including shader includes frame, steam_read and light.

const AIR_REACH: f32 = 1200.0;  // lit air is followed this far

fn forward(c: f32, g: f32) -> f32 {
    let d = 1.0 + g * g - 2.0 * g * c;
    return (1.0 - g * g) / (4.0 * PI * d * sqrt(d));
}

// A light's place along a ray. Seen from the light, equal angles of the ray receive equal light.
struct Passing { closest: f32, gap: f32, start_at: f32, angle: f32 }

fn passing(light: vec3f, origin: vec3f, dir: vec3f, a: f32, b: f32) -> Passing {
    let closest = dot(light - origin, dir);
    let gap = max(length(origin + dir * closest - light), 0.5);
    let start_at = atan((a - closest) / gap);
    return Passing(closest, gap, start_at, max(atan((b - closest) / gap) - start_at, 0.0));
}

fn place_along(w: Passing, share: f32) -> f32 { return w.closest + w.gap * tan(w.start_at + share * w.angle); }

// Light sent toward the camera per candela and per unit of haze.
fn airlight(w: Passing) -> f32 {
    var sum = 0.0;
    for (var k = 0; k < 4; k++) { sum += forward(-sin(w.start_at + (f32(k) + 0.5) * 0.25 * w.angle), 0.6); }
    return sum * 0.25 * w.angle / w.gap;
}

// Lit air between `a` and `b` along a ray, per unit of haze.
fn lit_air(origin: vec3f, dir: vec3f, a: f32, b: f32, dice: vec4f) -> vec3f {
    let end = min(b, AIR_REACH);
    if end <= a { return vec3f(0.0); }
    var light = vec3f(0.0);
    if frame.emitter_count > 0u {
        var color = vec3f(0.0);
        for (var i = 0u; i < frame.emitter_count; i++) { color += frame.emitters[i].intensity; }
        color /= max(luminance(color), 1e-6);
        for (var c = 0; c < 4; c++) {
            let w = passing(steam.clusters[c].xyz, origin, dir, a, end);
            let p = origin + dir * place_along(w, fract(dice.x + 0.25 * f32(c)));
            let i = vec4u(2u, 6u, 8u, 9u)[c];
            let seen = emitter_visibility(i, p, dice.yzw * 2.0 - 1.0) * steam_shadow(i, p);
            light += color * (steam.clusters[c].w * airlight(w) * seen);
        }
    }
    for (var i = 0u; i < frame.lamp_count; i++) {
        let w = passing(frame.lamps[i].position, origin, dir, a, end);
        let p = origin + dir * place_along(w, fract(dice.w + 0.618 * f32(i)));
        let beam = lamp_beam(i, p);
        if beam.g <= 0.0 { continue; }
        light += beam * (airlight(w) * lamp_visibility(i, p, dice.xy * 2.0 - 1.0));
    }
    return light;
}
