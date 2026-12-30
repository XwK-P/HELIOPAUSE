// Follows one view ray per block of pixels through steam and air, in two parts: up to the fire, and from it to
// the solid surface. Each part ends as the light it sends to the camera and the share it lets through. Air lit by
// the fire is left to steam_air_share.wgsl and steam_air_smooth.wgsl.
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

// At most this many steps along a ray. A block has `scale` times `fewer` pixels along each side: the rays are as fine as
// those of blocks of `scale`, and only fewer.
struct Effort { steps: u32, scale: u32, fewer: u32, spare: u32 }

const SKY: f32 = 20000.0;       // stands for no surface at all

struct Ray { origin: vec3f, dir: vec3f, enter: f32, leave: f32, footprint: f32 }
struct March {
    t: f32,
    light: vec3f,
    open: f32,      // share of the light behind that still gets through
    first: f32,     // where the steam begins, or 0
    half: f32,      // where it has taken half of the light, or 0
    steps: u32,
    lit: f32,       // how much this billow let through to the last step,
    second: f32,    // and how much the next one shaded it,
    third: f32,     // and the one after that
}

fn cross_box(origin: vec3f, dir: vec3f) -> vec2f {
    let safe = select(dir, vec3f(1e-6), abs(dir) < vec3f(1e-6));
    let a = (box_low() - origin) / safe;
    let b = (box_high() - origin) / safe;
    let near = min(a, b);
    let far = max(a, b);
    return vec2f(max(max(near.x, near.y), max(near.z, 0.0)), min(far.x, min(far.y, far.z)));
}

// Whether steam at `q` hides the light, 0 to 1. The cloud is nearly solid, so its extinction would only tell yes or
// no and paint it in flat patches. How far `q` lies under the surface or above it says which way the surface faces.
fn hides(q: vec3f, reach: f32, footprint: f32) -> f32 {
    let uv = grid_uv(q);
    let level = textureSampleLevel(cover, linear_clamp, uv, 0.0).x;
    if level <= DRY { return 0.0; }
    // The finest billows are left out, which nobody misses in a shadow.
    let depth = detailed(q, uv, max(footprint, max(reach * 0.4, FINEST_SHADE)), 0.5 * FACING).depth;
    // Fades in, or the cells of the grid would show as flat patches of light.
    let thick = min(THICKNESS * level, THICKEST) * smoothstep(DRY, 3.0 * DRY, level);
    return smoothstep(-FACING, FACING, depth) * (1.0 - exp(-thick * reach));
}
const FACING: f32 = 0.25;
const FINEST_SHADE: f32 = 0.26;    // m; from here on `billow_layer` drops its third look

// How the billows take the light, in shares of it: usually, and with the finest billows. The darker a cloud's creases and
// the brighter its crests, the clearer each billow stands out, and the whole sends about the same light to the camera.
// Tuned by judgment to a test stand's cloud at night in the photographs of docs/direction/reference.
override SHADED: f32 = select(0.7, 0.92, FINEST);       // what the next billow takes at most
override UNLIT: f32 = select(0.3, 0.1, FINEST);         // what is left of the scattered light deep between billows,
const UNLIT_LARGEST: f32 = 0.3;                         // with the finest billows also between the largest,
override LIT: f32 = select(1.0, 1.3, FINEST);           // and what a crest in the light gets of it
override SMALLEST: f32 = select(0.85, 0.92, FINEST);    // how one-sided the light may get on the smallest billows,
override LARGEST: f32 = select(0.4, 0.8, FINEST);       // and on the largest,
override BEHIND: f32 = select(0.3, 0.4, FINEST);        // and how much of that where none comes straight
override CREASE: f32 = select(0.35, 0.12, FINEST);      // what a crease keeps where light comes straight,
override CREST: f32 = select(1.0, 1.1, FINEST);         // and a crest,
override CREASE_BEHIND: f32 = select(0.3, 0.14, FINEST);    // and both where none does
override CREST_BEHIND: f32 = select(1.1, 1.3, FINEST);

// Light sent toward the camera by steam at `p`, per unit of extinction. Unless `fresh`, the last place's shadows are taken.
fn steam_glow(m: ptr<function, March>, p: vec3f, uv: vec3f, dir: vec3f, here: Look, footprint: f32, fresh: bool) -> vec3f {
    let soft = textureSampleLevel(glow, linear_clamp, uv, 0.0).rgb * frame.steam_lit;
    let sharp = textureSampleLevel(direct, linear_clamp, uv, 0.0).rgb * frame.steam_lit;
    let aim = textureSampleLevel(toward, linear_clamp, uv, 0.0).xyz;
    let one_sided = min(length(aim), 1.0);
    let l = aim / max(one_sided, 1e-3);
    // Two looks toward the light find the shadow of this billow and of the next one, and at Ultra a third goes beyond. The
    // light grid itself knows the shade behind the largest billows, so little is added there.
    let eddy = eddy_size(p);
    let large = smoothstep(1.0, 4.0, eddy);
    let near = 0.12 * eddy;
    let far = 0.5 * eddy;
    // Of the places behind the first one little is seen, and they take over what was found there.
    if fresh && (*m).open > 0.25 { (*m).lit = 1.0 - hides(p + l * near, near, footprint); }
    let lit = (*m).lit;
    // Where this billow already hides the light, the second look goes along the cloud's surface instead. What
    // reaches the shade comes past the billows beside it, and that gives them their shape there.
    let inside = textureSampleLevel(inward, linear_clamp, uv, 0.0).xyz;
    let along = l - inside * dot(l, inside) / max(dot(inside, inside), 0.01);
    let aside = normalize(mix(along - 0.5 * inside + vec3f(0.0, 0.3, 0.0), l, lit) + vec3f(0.0, 1e-4, 0.0));
    if fresh && (*m).open > 0.8 {
        plain = true;
        (*m).second = hides(p + aside * far, far, footprint);
        // Without one, the shade of a shred in front would lie on the column behind it.
        if FINEST {
            (*m).third = 0.0;
            if large < 1.0 { (*m).third = (1.0 - large) * hides(p + l * 1.5 * eddy, eddy, footprint); }
        }
        plain = false;
    }
    let second = max((*m).second, 0.9 * (*m).third);
    let shadow = lit * (1.0 - SHADED * second);
    var relief = mix(mix(1.0, UNLIT, second), LIT, lit);
    if FINEST { relief = mix(mix(1.0, mix(UNLIT, UNLIT_LARGEST, large), second), LIT, lit) * (1.0 - 0.5 * (*m).third * one_sided); }
    let c = dot(l, dir);
    let phase = 0.3 * forward(c, 0.8 * one_sided) + 0.7 * forward(c, 0.25 * one_sided);
    let fold = mix(CREASE, CREST, smoothstep(0.0, 0.7, here.crest));
    // On the cloud's far side no light comes straight, and what has wandered through reaches every side of a billow.
    let straight = luminance(sharp) / max(luminance(sharp) + 0.3 * luminance(soft), 1e-9);
    let sided = min(one_sided * 1.6, mix(SMALLEST, LARGEST, large)) * mix(BEHIND, 1.0, straight);
    // Its creases are what shapes it there, and in the shade of another billow.
    let shape = mix(mix(CREASE_BEHIND, CREST_BEHIND, smoothstep(0.2, 0.95, here.crest)), fold, straight * shadow);
    let light = shape * soft * relief * mix(1.0, shadow, sided) * 1.5 + fold * sharp * phase * shadow;
    if FINEST { return light * mix(1.17, 0.95, large); }
    return light;
}

struct Found { t: f32, look: Look }

// Narrows down where between `a` (clear) and `b` (steam) the steam begins, to a part of the usual step `ds`: the
// distance, and `detailed` there.
fn surface(r: Ray, a: f32, b: f32, there: Look, ds: f32, blur: f32, rim: f32) -> Found {
    var low = a;
    var high = b;
    var found = there;
    for (var k = 0; k < 4 && high - low > mix(0.3, 0.1, rim) * ds; k++) {
        let middle = 0.5 * (low + high);
        let p = r.origin + r.dir * middle;
        let here = detailed(p, grid_uv(p), blur, 0.0);
        // At a rim, short steps show how the steam begins, so they start farther out.
        if here.thick * ds > mix(0.7, 0.15, rim) { high = middle; found = here; } else { low = middle; }
    }
    return Found(high, found);
}

// Where the map of blocks reads nothing at `p`, the next five cells along each axis hold nothing either.
// Cells shrink toward the bucket, so the distance is measured on the grid itself.
fn empty_stretch(r: Ray, p: vec3f, uv: vec3f) -> f32 {
    let beyond = grid_point(uv + sign(r.dir) * 5.0 / steam.cells);
    let reach = abs(beyond - p) / max(abs(r.dir), vec3f(1e-3));
    return max(min(reach.x, min(reach.y, reach.z)), 0.3);
}

// How many usual steps to go on through clear air, `t` from the camera. The farther outside the cloud's surface the place
// lies, the more. Long steps beside the surface miss wisps now and then, which are seen to come and go. Close by they
// tear holes, so there they are the usual ones. Tuned by judgment.
fn stride(t: f32, depth: f32) -> f32 {
    let beside = clamp(1.0 + (depth + 0.5) / LOWEST_CUT, 0.0, 1.0);
    let far = select(3.0, 1.5, effort.scale == 1u);
    return mix(4.0, mix(1.0, far, smoothstep(8.0, 20.0, t)), beside);
}

fn walk(m: ptr<function, March>, r: Ray, stop: f32) {
    var t = max((*m).t, r.enter);
    let end = min(stop, r.leave);
    var clear = true;
    var before = t;
    var looked = -1e9;
    while t < end && (*m).open > 0.012 && (*m).steps < effort.steps {
        (*m).steps++;
        let p = r.origin + r.dir * t;
        let uv = grid_uv(p);
        let last = before;
        before = t;
        let around = textureSampleLevel(cover, linear_clamp, uv, 0.0);
        if around.y <= 0.0 { t += empty_stretch(r, p, uv); clear = true; continue; }
        let ds = max(0.10 + 0.13 * eddy_size(p), r.footprint * t * 1.5);
        // Half as much steam as the air dissolves: no billow reaches this far.
        if around.x < 0.5 * DRY { t += ds * stride(t, -1.0); clear = true; continue; }
        var here = detailed(p, uv, r.footprint * t, 0.0);
        let rim = at_rim;
        if here.thick <= 0.0 { t += ds * stride(t, here.depth); clear = true; continue; }
        if clear && here.thick * ds > 0.7 {
            // The surface lies between here and the last step, which was a long one in clear air. Unless it is looked
            // for, the cloud is cut into terraces as far apart as the steps.
            let found = surface(r, last, t, here, ds, r.footprint * t, rim);
            t = found.t;
            here = found.look;
        }
        clear = here.thick * ds < 0.1;
        // A rim is thin and fine, so it takes shorter steps, and not each of them looks toward the light anew.
        var step = ds;
        if FINEST { step *= mix(1.0 - 0.6 * rim, 1.0, smoothstep(1.0, 5.0, here.thick * ds)); }
        if here.thick > 0.002 {
            let lost = exp(-here.thick * step);
            let q = r.origin + r.dir * t;
            let fresh = !FINEST || t > looked;
            if fresh { looked = t + 0.9 * ds; }
            let seen = steam_glow(m, q, grid_uv(q), r.dir, here, r.footprint * t, fresh);
            (*m).light += seen * through_air(t) * (*m).open * (1.0 - lost);
            if (*m).open >= 0.5 && (*m).open * lost < 0.5 { (*m).half = t + log(2.0 * (*m).open) / here.thick; }
            (*m).open *= lost;
            if (*m).open < 0.95 && (*m).first <= 0.0 { (*m).first = t; }
        }
        t += step;
    }
    (*m).t = max(t, (*m).t);
}

// Where on the picture the steam at distance `t` was in the last frame, as seen from where it is now. The ray
// was drawn with this frame's sub-pixel shift, the last frame's matrix has none.
fn movement(r: Ray, uv: vec2f, t: f32) -> vec2f {
    let p = r.origin + r.dir * t;
    let v = billow_speed(p, textureSampleLevel(flow, linear_clamp, grid_uv(p), 0.0).xyz);
    let q = frame.prev_view_proj * vec4f(p - v * steam.passed, 1.0);
    return vec2f(q.x / q.w, -q.y / q.w) * 0.5 + 0.5 - uv + vec2f(frame.jitter.x, -frame.jitter.y) * 0.5;
}

@compute @workgroup_size(8, 8, 1)
fn march(@builtin(global_invocation_id) id: vec3u) {
    let n = textureDimensions(out_front);
    if any(id.xy >= n) { return; }
    let full = vec2i(frame.size);
    let uv = (vec2f(id.xy) + 0.5 + frame.ray_corner) / vec2f(n);
    // The pixels around the ray. A window whose size isn't a multiple of the blocks stretches them a little.
    let corner = vec2i(round(uv * frame.size - 0.5 * f32(effort.scale)));
    var depth = 1.0;
    for (var k = 0u; k < effort.scale * effort.scale; k++) {
        let at = clamp(corner + vec2i(vec2u(k % effort.scale, k / effort.scale)), vec2i(0), full - 1);
        depth = min(depth, textureLoad(solid_depth, at, 0));
    }
    let dir = view_ray(uv);
    gaze = dir;
    var end = SKY;
    if depth > 0.0 { end = min(length(world_from_depth(uv, depth) - frame.camera), SKY); }
    let across = cross_box(frame.camera, dir);
    let footprint = length(view_ray(uv + vec2f(0.0, 1.0 / f32(n.y * effort.fewer))) - dir);
    let ray = Ray(frame.camera, dir, across.x, across.y, footprint);
    let split = clamp(max(fire_split(frame.camera, dir), air_begins(dir)), 0.0, end);
    let noise = pixel_noise(id.xy);
    let start = max(across.x, 0.0) + noise.x * max(0.4, footprint * across.x);

    var front = March(start, vec3f(0.0), 1.0, 0.0, 0.0, 0u, 1.0, 0.0, 0.0);
    walk(&front, ray, split);
    var back = March(max(front.t, split), vec3f(0.0), 1.0, 0.0, 0.0, front.steps, front.lit, front.second, front.third);
    if front.open > 0.012 { walk(&back, ray, end); }
    let first = select(vec2f(front.first, back.first), vec2f(1e9), vec2f(front.first, back.first) <= vec2f(0.0));
    let lamps = beams(frame.camera, dir, min(air_begins(dir), split), split, end, first, vec2f(front.open, back.open), noise);
    textureStore(out_front, id.xy, vec4f(min(front.light + lamps.front, vec3f(6.0e4)), select(front.open, 0.0, front.open <= 0.012)));
    textureStore(out_back, id.xy, vec4f(min(back.light + lamps.back, vec3f(6.0e4)), select(back.open, 0.0, back.open <= 0.012)));
    textureStore(out_span, id.xy, vec4f(end, front.first, back.first, select(back.half, front.half, front.half > 0.0)));
    let t = select(back.first, front.first, front.first > 0.0 && front.open < 0.5);
    var moved = vec4f(0.0);
    var share = 1.0 - front.open * back.open;
    // Before the sky even thin shreds count as cloud, or they would be averaged with places they have never been.
    if FINEST && end >= SKY { share = 1.0 - pow(1.0 - share, 6.0); }
    if t > 0.0 { moved = vec4f(movement(ray, uv, t), 1.0, t) * share; }
    textureStore(out_moved, id.xy, moved);
}
