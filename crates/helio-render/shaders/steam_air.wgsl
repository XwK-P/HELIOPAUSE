// Air that the lamps light, with three looks along each beam that can be seen.
// The including shader includes frame, light and air.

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

// Light that the lamps' beams in the air send along a ray up to `end`: what comes from before `split`, and from behind it.
// Of each beam's light from beyond the steam at `first`, x before the split and y behind it, only the share `open` is left.
struct Beams { front: vec3f, back: vec3f }

fn beams(origin: vec3f, dir: vec3f, start: f32, split: f32, end: f32, first: vec2f, open: vec2f, dice: vec4f) -> Beams {
    var out = Beams(vec3f(0.0), vec3f(0.0));
    let reach = min(end, AIR_REACH);
    if frame.haze <= 0.0 || reach <= start { return out; }
    for (var i = 0u; i < frame.lamp_count; i++) {
        let part = in_beam(i, origin, dir, start, reach);
        if part.y <= part.x { continue; }
        let w = passing(frame.lamps[i].position, origin, dir, part.x, part.y);
        let light = airlight(w) * frame.haze * frame.exposure;
        if luminance(frame.lamps[i].intensity) * light < FAINT { continue; }
        for (var k = 0; k < 3; k++) {
            let t = place_along(w, (fract(dice.w + 0.618 * f32(i)) + f32(k)) / 3.0);
            let p = origin + dir * t;
            let one = lamp_beam(i, p) * lamp_visibility(i, p, dice.xy * 2.0 - 1.0) * (light / 3.0);
            if t < split { out.front += one * select(1.0, open.x, t > first.x); } else { out.back += one * select(1.0, open.y, t > first.y); }
        }
    }
    return out;
}
const FAINT: f32 = 0.00002;     // of light times exposure: nobody sees a beam in the air that adds less. Tuned by judgment.
