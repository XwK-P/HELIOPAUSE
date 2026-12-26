// How much of the lit air lies in shadow, and the air that the lamps light. A look or three for each light and
// stretch of air: steam_air_smooth.wgsl averages what neighbors found.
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

// The stretch of a ray that lies in the beam of lamp `i`, within `a` to `b`. Nothing if the second is not larger.
fn in_beam(i: u32, origin: vec3f, dir: vec3f, a: f32, b: f32) -> vec2f {
    let l = frame.lamps[i];
    // From the place nearest the lamp, or a kilometer away the squares below would lose the beam to rounding.
    let near = dot(l.position - origin, dir);
    let m = origin + dir * near - l.position;
    let c2 = l.cos_outer * l.cos_outer;
    let turn = dot(dir, l.direction);
    let ahead = dot(m, l.direction);
    let k = select(turn * turn - c2, 1e-5, abs(turn * turn - c2) < 1e-5);
    let half = turn * ahead;
    let under = half * half - k * (ahead * ahead - c2 * dot(m, m));
    if under <= 0.0 { return vec2f(0.0); }
    let one = (-half - sqrt(under)) / k;
    let two = (-half + sqrt(under)) / k;
    var part = vec2f(min(one, two), max(one, two));
    if k < 0.0 {
        // Both ends lie on the beam, or both on its image behind the lamp.
        if ahead + turn * 0.5 * (one + two) <= 0.0 { return vec2f(0.0); }
    } else {
        part = select(vec2f(-1e9, part.x), vec2f(part.y, 1e9), turn > 0.0);
    }
    return vec2f(max(part.x + near, a), min(part.y + near, b));
}

// Air lit by the lamps between `a` and `b` along a ray, per unit of haze.
fn lamp_air(origin: vec3f, dir: vec3f, a: f32, b: f32, dice: vec4f) -> vec3f {
    let end = min(b, AIR_REACH);
    if end <= a { return vec3f(0.0); }
    var light = vec3f(0.0);
    for (var i = 0u; i < frame.lamp_count; i++) {
        let part = in_beam(i, origin, dir, a, end);
        if part.y <= part.x { continue; }
        let w = passing(frame.lamps[i].position, origin, dir, part.x, part.y);
        var beam = vec3f(0.0);
        for (var k = 0; k < 3; k++) {
            let p = origin + dir * place_along(w, (fract(dice.w + 0.618 * f32(i)) + f32(k)) / 3.0);
            beam += lamp_beam(i, p) * lamp_visibility(i, p, dice.xy * 2.0 - 1.0);
        }
        light += beam * (airlight(w) / 3.0);
    }
    return light;
}
