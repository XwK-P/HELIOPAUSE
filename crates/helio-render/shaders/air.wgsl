// Light that clear night air sends toward the camera when the fire or a lamp shines through it. What a point of
// light gives to a whole stretch of air is worked out in one go, without noise and without shadow.
// The including shader includes frame and steam_read.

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

// Air lit by the whole fire between `a` and `b` along a ray, per unit of haze, as if nothing stood in the way.
fn fire_air(origin: vec3f, dir: vec3f, a: f32, b: f32) -> f32 {
    let end = min(b, AIR_REACH);
    if end <= a { return 0.0; }
    var light = 0.0;
    for (var c = 0; c < 4; c++) { light += steam.clusters[c].w * airlight(passing(steam.clusters[c].xyz, origin, dir, a, end)); }
    return light;
}
