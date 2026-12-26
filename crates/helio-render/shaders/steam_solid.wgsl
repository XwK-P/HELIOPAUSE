// What the steam cannot enter: the ground, the trench's walls and floor, the bucket.
// The tower is open steelwork and is left out.

const WALL_HEIGHT: f32 = 1.5;
const WALL_THICKNESS: f32 = 0.35;
const BUCKET_REACH: f32 = 1.6;

// Every solid cell above the ground is inside this box, for cells up to `h` in size.
fn near_solids(p: vec3f, h: vec3f) -> bool {
    return p.y < steam.impact.y + 1.0 + h.y && p.x > steam.impact.x - BUCKET_REACH - 2.0 * h.x
        && p.x < steam.trench_x.y + 2.0 * h.x && abs(p.z) < steam.trench_half + WALL_THICKNESS + 2.0 * h.z;
}

fn is_solid(p: vec3f, h: vec3f) -> bool {
    if p.y < steam.trench_floor { return true; }
    let inside = abs(p.z) < steam.trench_half && p.x < steam.trench_x.y;
    if p.y < 0.0 { return !(inside && p.x > steam.impact.x); }
    if p.x < steam.impact.x - BUCKET_REACH || p.x > steam.trench_x.y { return false; }
    let from_wall = abs(p.z) - steam.trench_half;
    if p.y < WALL_HEIGHT && from_wall >= 0.0 && from_wall < max(WALL_THICKNESS, h.z) { return true; }
    // The bucket's curved plate turns the jet from down to +x.
    let turn = steam.impact.y + 0.6;
    let from_center = vec2f(p.x - (steam.impact.x + turn - 1.4), p.y - (turn + 0.1));
    return inside && from_center.x < 0.0 && from_center.y < 0.0 && dot(from_center, from_center) > turn * turn;
}
