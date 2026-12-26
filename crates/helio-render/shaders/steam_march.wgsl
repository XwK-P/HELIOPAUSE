// Follows one view ray per 2 by 2 pixels through steam and air, in two parts: up to the fire, and from it to
// the solid surface. Each part ends as the light it sends to the camera and the share it lets through. Air lit by
// the fire is left to steam_air_smooth.wgsl, which gets the share of it that is not in shadow.
//!include frame
//!include steam_read
//!include steam_density

@group(1) @binding(0) var flow: texture_3d<f32>;
@group(1) @binding(1) var cover: texture_3d<f32>;
@group(1) @binding(2) var drift_a: texture_3d<f32>;
@group(1) @binding(3) var drift_b: texture_3d<f32>;
@group(1) @binding(4) var billows: texture_3d<f32>;
@group(1) @binding(5) var glow: texture_3d<f32>;
@group(1) @binding(6) var direct: texture_3d<f32>;
@group(1) @binding(7) var toward: texture_3d<f32>;
@group(1) @binding(8) var solid_depth: texture_depth_2d;
@group(1) @binding(9) var shadow_maps: texture_depth_2d_array;
@group(1) @binding(10) var shadow_sampler: sampler_comparison;
@group(1) @binding(11) var out_front: texture_storage_2d<rgba16float, write>;
@group(1) @binding(12) var out_back: texture_storage_2d<rgba16float, write>;
@group(1) @binding(13) var out_span: texture_storage_2d<rgba16float, write>;
@group(1) @binding(14) var out_moved: texture_storage_2d<rgba16float, write>;
@group(1) @binding(15) var<uniform> effort: Effort;
@group(1) @binding(16) var inward: texture_3d<f32>;
//!include light
//!include air
//!include steam_air

struct Effort { steps: u32, scale: u32, spare: vec2u }

const SKY: f32 = 20000.0;       // stands for no surface at all

struct Ray { origin: vec3f, dir: vec3f, enter: f32, leave: f32, footprint: f32 }
struct March { t: f32, light: vec3f, open: f32, first: f32, steps: u32 }

fn cross_box(origin: vec3f, dir: vec3f) -> vec2f {
    let safe = select(dir, vec3f(1e-6), abs(dir) < vec3f(1e-6));
    let a = (box_low() - origin) / safe;
    let b = (box_high() - origin) / safe;
    let near = min(a, b);
    let far = max(a, b);
    return vec2f(max(max(near.x, near.y), max(near.z, 0.0)), min(far.x, min(far.y, far.z)));
}

const SHADE: f32 = 0.6;         // how dark the side of a billow turned away from the light is
const SEEP: f32 = 0.11;         // how slowly light that keeps being thrown forward dies out in there

fn shade_depth(q: vec3f, reach: f32, footprint: f32) -> f32 {
    let uv = grid_uv(q);
    let s = steam_at(uv);
    if is_empty(q, s) { return 0.0; }
    return detailed(q, uv, s, max(footprint, reach * 0.4)).x;
}

// Light sent toward the camera by steam at `p`, per unit of extinction.
fn steam_glow(p: vec3f, uv: vec3f, dir: vec3f, here: vec2f, footprint: f32) -> vec3f {
    let soft = textureSampleLevel(glow, linear_clamp, uv, 0.0).rgb;
    let sharp = textureSampleLevel(direct, linear_clamp, uv, 0.0).rgb;
    let aim = textureSampleLevel(toward, linear_clamp, uv, 0.0).xyz;
    let one_sided = min(length(aim), 1.0);
    let l = aim / max(one_sided, 1e-3);
    // Two looks toward the light find the shadow of this billow and of the next one.
    let eddy = eddy_size(p);
    let large = smoothstep(1.0, 4.0, eddy);
    let near = 0.12 * eddy;
    let far = 0.5 * eddy;
    let first = shade_depth(p + l * near, near, footprint) * near;
    let lit = exp(-first * SHADE);
    // Where this billow already hides the light, the second look goes along the cloud's surface instead. What
    // reaches the shade comes past the billows beside it, and that gives them their shape there.
    let inside = textureSampleLevel(inward, linear_clamp, uv, 0.0).xyz;
    let along = l - inside * dot(l, inside) / max(dot(inside, inside), 0.01);
    let aside = normalize(mix(along - 0.5 * inside + vec3f(0.0, 0.3, 0.0), l, lit) + vec3f(0.0, 1e-4, 0.0));
    let second = shade_depth(p + aside * far, far, footprint) * (far - near);
    let hidden = first + second;
    let shadow = mix(exp(-hidden * SHADE), exp(-hidden * SEEP), mix(0.3, 0.5, large));
    let relief = mix(mix(0.3, 1.0, exp(-second * 0.3)), 1.0, lit);
    let c = dot(l, dir);
    let phase = 0.3 * forward(c, 0.8 * one_sided) + 0.7 * forward(c, 0.25 * one_sided);
    let fold = mix(0.35, 1.0, smoothstep(0.0, 0.7, here.y));
    // On the cloud's far side no light comes straight, and what has wandered through reaches every side of a billow.
    let straight = luminance(sharp) / max(luminance(sharp) + 0.3 * luminance(soft), 1e-9);
    // The light grid itself knows the shade behind the largest billows, so little is added there.
    let sided = min(one_sided * 1.6, mix(0.85, 0.4, large)) * mix(0.3, 1.0, straight);
    // Its creases are what shapes it there, and in the shade of another billow.
    let shape = mix(mix(0.3, 1.1, smoothstep(0.2, 0.95, here.y)), fold, straight * shadow);
    return shape * soft * relief * mix(1.0, shadow, sided) * 1.5 + fold * sharp * phase * shadow;
}

// Narrows down where between `a` (clear) and `b` (steam) the steam begins: the distance, and `detailed` there.
fn surface(r: Ray, a: f32, b: f32, blur: f32) -> vec3f {
    var low = a;
    var high = b;
    var found = vec2f(0.0);
    for (var k = 0; k < 3; k++) {
        let middle = 0.5 * (low + high);
        let p = r.origin + r.dir * middle;
        let uv = grid_uv(p);
        let here = detailed(p, uv, steam_at(uv), blur);
        if here.x * (b - a) > 0.7 { high = middle; found = here; } else { low = middle; }
    }
    if found.x == 0.0 {
        let p = r.origin + r.dir * b;
        let uv = grid_uv(p);
        found = detailed(p, uv, steam_at(uv), blur);
    }
    return vec3f(high, found);
}

// Where the map of blocks reads nothing at `p`, the next five cells along each axis hold nothing either.
// Cells shrink toward the bucket, so the distance is measured on the grid itself.
fn empty_stretch(r: Ray, p: vec3f, uv: vec3f) -> f32 {
    let beyond = grid_point(uv + sign(r.dir) * 5.0 / steam.cells);
    let reach = abs(beyond - p) / max(abs(r.dir), vec3f(1e-3));
    return max(min(reach.x, min(reach.y, reach.z)), 0.3);
}

fn walk(m: ptr<function, March>, r: Ray, stop: f32) {
    var t = max((*m).t, r.enter);
    let end = min(stop, r.leave);
    var clear = true;
    while t < end && (*m).open > 0.012 && (*m).steps < effort.steps {
        (*m).steps++;
        let p = r.origin + r.dir * t;
        let uv = grid_uv(p);
        let size = cell_size(p);
        let around = textureSampleLevel(cover, linear_clamp, uv, 0.0).xyz;
        let across = size / max(abs(r.dir), vec3f(1e-3));
        let cells = min(across.x, min(across.y, across.z));
        if around.y <= 0.0 { t += empty_stretch(r, p, uv); clear = true; continue; }
        let ds = max(0.08 + 0.10 * eddy_size(p), r.footprint * t * 1.2);
        if around.x <= DRY || mix(1.0, around.z, evenness(p)) < LOWEST_CUT { t += max(ds * 1.5, cells); clear = true; continue; }
        let s = steam_in(uv, around);
        if is_empty(p, s) { t += ds * 1.5; clear = true; continue; }
        var here = detailed(p, uv, s, r.footprint * t);
        if clear && here.x * ds > 0.7 {
            // The surface lies between here and the last step: look for it, or its edge would be as rough as the steps.
            let found = surface(r, t - ds, t, r.footprint * t);
            t = found.x;
            here = found.yz;
        }
        clear = here.x * ds < 0.1;
        if here.x > 0.002 {
            let lost = exp(-here.x * ds);
            let q = r.origin + r.dir * t;
            let seen = steam_glow(q, grid_uv(q), r.dir, here, r.footprint * t);
            (*m).light += seen * through_air(t) * (*m).open * (1.0 - lost);
            (*m).open *= lost;
            if (*m).open < 0.95 && (*m).first <= 0.0 { (*m).first = t; }
        }
        t += ds;
    }
    (*m).t = max(t, (*m).t);
}

// Steam and air from `a` to `b`. Returns the share of the fire's light on the air that is not in shadow.
fn part(m: ptr<function, March>, r: Ray, a: f32, b: f32, noise: vec4f) -> f32 {
    walk(m, r, b);
    if frame.haze <= 0.0 { return 0.0; }
    let first = select(b, clamp((*m).first, a, b), (*m).first > 0.0);
    var fire = fire_air_seen(r.origin, r.dir, a, first, noise);
    var lamps = lamp_air(r.origin, r.dir, a, first, noise);
    if first < b && (*m).open > 0.05 {
        fire += (*m).open * fire_air_seen(r.origin, r.dir, first, b, noise.yzwx);
        lamps += (*m).open * lamp_air(r.origin, r.dir, first, b, noise.yzwx);
    }
    (*m).light += lamps * frame.haze * frame.exposure;
    return fire.y / max(fire.x, 1e-9);
}

// Where on the picture the steam at distance `t` was in the last frame, as seen from where it is now. The ray
// was drawn with this frame's sub-pixel shift, the last frame's matrix has none.
fn movement(r: Ray, uv: vec2f, t: f32) -> vec2f {
    let p = r.origin + r.dir * t;
    let v = billow_speed(p, textureSampleLevel(flow, linear_clamp, grid_uv(p), 0.0).xyz);
    // The steam takes no step longer than its own, and none while the game is paused.
    let q = frame.prev_view_proj * vec4f(p - v * min(frame.dt, steam.dt), 1.0);
    return vec2f(q.x / q.w, -q.y / q.w) * 0.5 + 0.5 - uv + vec2f(frame.jitter.x, -frame.jitter.y) * 0.5;
}

@compute @workgroup_size(8, 8, 1)
fn march(@builtin(global_invocation_id) id: vec3u) {
    let n = textureDimensions(out_front);
    if any(id.xy >= n) { return; }
    let full = vec2i(frame.size);
    let corner = vec2i(id.xy * effort.scale);
    var depth = 1.0;
    for (var k = 0u; k < effort.scale * effort.scale; k++) {
        let at = min(corner + vec2i(vec2u(k % effort.scale, k / effort.scale)), full - 1);
        depth = min(depth, textureLoad(solid_depth, at, 0));
    }
    let uv = (vec2f(id.xy) + 0.5 + corner_of_block()) / vec2f(n);
    let dir = view_ray(uv);
    var end = SKY;
    if depth > 0.0 { end = min(length(world_from_depth(uv, depth) - frame.camera), SKY); }
    let across = cross_box(frame.camera, dir);
    let footprint = length(view_ray(uv + vec2f(0.0, 1.0 / f32(n.y))) - dir);
    let ray = Ray(frame.camera, dir, across.x, across.y, footprint);
    let split = clamp(max(fire_split(frame.camera, dir), air_begins(dir)), 0.0, end);
    let noise = pixel_noise(id.xy);
    let first = max(across.x, 0.0) + noise.x * max(0.4, footprint * across.x);

    var front = March(first, vec3f(0.0), 1.0, 0.0, 0u);
    let seen_front = part(&front, ray, min(air_begins(dir), split), split, noise);
    var back = March(max(front.t, split), vec3f(0.0), 1.0, 0.0, front.steps);
    var seen_back = seen_front;
    if front.open > 0.012 { seen_back = part(&back, ray, split, end, noise.yzwx); }
    textureStore(out_front, id.xy, vec4f(min(front.light, vec3f(6.0e4)), select(front.open, 0.0, front.open <= 0.012)));
    textureStore(out_back, id.xy, vec4f(min(back.light, vec3f(6.0e4)), select(back.open, 0.0, back.open <= 0.012)));
    textureStore(out_span, id.xy, vec4f(end, front.first, back.first, seen_front));
    let t = select(back.first, front.first, front.first > 0.0 && front.open < 0.5);
    var moved = vec3f(0.0);
    let solid = 1.0 - front.open * back.open;
    if t > 0.0 { moved = vec3f(movement(ray, uv, t) * solid, solid); }
    textureStore(out_moved, id.xy, vec4f(moved, seen_back));
}
