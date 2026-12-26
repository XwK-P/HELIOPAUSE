// How much of the lit air lies in shadow, and the air that the lamps light. One look for each light and stretch
// of air: steam_air_smooth.wgsl averages what neighbors found.
// The including shader includes frame, steam_read, light and air.

// The fire's light on the air between `a` and `b`: as if nothing stood in the way, and what really arrives.
fn fire_air_seen(origin: vec3f, dir: vec3f, a: f32, b: f32, dice: vec4f) -> vec2f {
    let end = min(b, AIR_REACH);
    if end <= a || frame.emitter_count == 0u { return vec2f(0.0); }
    var light = vec2f(0.0);
    for (var c = 0; c < 4; c++) {
        let w = passing(steam.clusters[c].xyz, origin, dir, a, end);
        let p = origin + dir * place_along(w, fract(dice.x + 0.25 * f32(c)));
        let i = vec4u(2u, 6u, 8u, 9u)[c];
        let seen = emitter_visibility(i, p, dice.yzw * 2.0 - 1.0) * steam_shadow(i, p);
        light += steam.clusters[c].w * airlight(w) * vec2f(1.0, seen);
    }
    return light;
}

// Air lit by the lamps between `a` and `b` along a ray, per unit of haze.
fn lamp_air(origin: vec3f, dir: vec3f, a: f32, b: f32, dice: vec4f) -> vec3f {
    let end = min(b, AIR_REACH);
    if end <= a { return vec3f(0.0); }
    var light = vec3f(0.0);
    for (var i = 0u; i < frame.lamp_count; i++) {
        let w = passing(frame.lamps[i].position, origin, dir, a, end);
        let p = origin + dir * place_along(w, fract(dice.w + 0.618 * f32(i)));
        let beam = lamp_beam(i, p);
        if beam.g <= 0.0 { continue; }
        light += beam * (airlight(w) * lamp_visibility(i, p, dice.xy * 2.0 - 1.0));
    }
    return light;
}
