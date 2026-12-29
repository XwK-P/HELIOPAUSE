// Light that clear night air sends toward the camera when the fire or a lamp shines through it. What a point of
// light gives to a whole stretch of air is worked out in one go, without noise and without shadow.
// The including shader includes frame and steam_read.

const AIR_REACH: f32 = 1200.0;  // lit air is followed this far

// The mirrored camera stands under the ground: the air before its ray comes up is that before the puddle, which
// the camera itself sees.
fn air_begins(dir: vec3f) -> f32 {
    return select(0.0, max(-frame.camera.y, 0.0) / max(dir.y, 1e-4), frame.mirror > 0.5);
}

// Where the open air along a ray ends, at the steam or at a surface. x: the surface, y and z: where steam begins
// before the fire and behind it, or 0.
fn open_air(span: vec4f) -> f32 {
    let first = select(select(span.x, span.z, span.z > 0.0), span.y, span.y > 0.0);
    return min(first, AIR_REACH);
}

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

// Light that reaches the camera per candela and per unit of haze. On its way it loses what a surface loses at the
// place where the ray passes the light.
fn airlight(w: Passing) -> f32 {
    var sum = 0.0;
    for (var k = 0; k < 4; k++) { sum += forward(-sin(w.start_at + (f32(k) + 0.5) * 0.25 * w.angle), 0.6); }
    let brightest = clamp(w.closest, place_along(w, 0.0), place_along(w, 1.0));
    return sum * 0.25 * w.angle / w.gap * through_air(brightest);
}

// Air lit by the whole fire between `a` and `b` along a ray, per unit of haze, as if nothing stood in the way.
fn fire_air(origin: vec3f, dir: vec3f, a: f32, b: f32) -> f32 {
    let end = min(b, AIR_REACH);
    if end <= a { return 0.0; }
    var light = 0.0;
    for (var c = 0; c < 4; c++) { light += steam.clusters[c].w * airlight(passing(steam.clusters[c].xyz, origin, dir, a, end)); }
    return light;
}
