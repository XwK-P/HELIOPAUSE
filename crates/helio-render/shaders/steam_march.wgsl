// Follows one view ray per 2 by 2 pixels through steam and air, in two parts: up to the fire, and from it to
// the solid surface. Each part ends as the light it sends to the camera and the share it lets through.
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
@group(1) @binding(14) var<uniform> effort: Effort;
//!include light

struct Effort { steps: u32, air_samples: u32, scale: u32, spare: u32 }

const SKY: f32 = 20000.0;       // stands for no surface at all
const AIR_REACH: f32 = 1200.0;  // lit air is followed this far

struct Ray { origin: vec3f, dir: vec3f, enter: f32, leave: f32, footprint: f32 }
struct March { t: f32, light: vec3f, open: f32, first: f32, steps: u32 }

fn forward(c: f32, g: f32) -> f32 {
    let d = 1.0 + g * g - 2.0 * g * c;
    return (1.0 - g * g) / (4.0 * PI * d * sqrt(d));
}

fn cross_box(origin: vec3f, dir: vec3f) -> vec2f {
    let safe = select(dir, vec3f(1e-6), abs(dir) < vec3f(1e-6));
    let a = (box_low() - origin) / safe;
    let b = (box_high() - origin) / safe;
    let near = min(a, b);
    let far = max(a, b);
    return vec2f(max(max(near.x, near.y), max(near.z, 0.0)), min(far.x, min(far.y, far.z)));
}

// Light sent toward the camera by steam at `p`, per unit of extinction.
fn steam_glow(p: vec3f, uv: vec3f, dir: vec3f, here: vec2f, level: f32, footprint: f32) -> vec3f {
    let soft = textureSampleLevel(glow, linear_clamp, uv, 0.0).rgb;
    let sharp = textureSampleLevel(direct, linear_clamp, uv, 0.0).rgb;
    let aim = textureSampleLevel(toward, linear_clamp, uv, 0.0).xyz;
    let even = length(aim);
    let l = aim / max(even, 1e-3);
    // One look toward the light finds the shadow of the next billow.
    let reach = 0.35 * eddy_size(p);
    let q = p + l * reach;
    let quv = grid_uv(q);
    let there = detailed(q, quv, textureSampleLevel(flow, linear_clamp, quv, 0.0).w, level, max(footprint, reach * 0.3)).x;
    let shadow = exp(-min(there, 12.0) * reach * 0.45);
    let c = dot(l, dir);
    let phase = 0.3 * forward(c, 0.8 * even) + 0.7 * forward(c, 0.25 * even);
    let fold = mix(0.3, 1.0, smoothstep(0.0, 0.8, here.y));
    return soft * fold * mix(0.45, 1.0, shadow) + sharp * phase * shadow;
}

fn walk(m: ptr<function, March>, r: Ray, stop: f32) {
    var t = max((*m).t, r.enter);
    let end = min(stop, r.leave);
    while t < end && (*m).open > 0.012 && (*m).steps < effort.steps {
        (*m).steps++;
        let p = r.origin + r.dir * t;
        let uv = grid_uv(p);
        let size = cell_size(p);
        let near = textureSampleLevel(cover, nearest_clamp, uv, 0.0).y;
        if near <= DRY {
            let block = 4.0 * size / max(abs(r.dir), vec3f(1e-3));
            t += max(min(block.x, min(block.y, block.z)), 0.3);
            continue;
        }
        let level = textureSampleLevel(cover, linear_clamp, uv, 0.0).x;
        let w = textureSampleLevel(flow, linear_clamp, uv, 0.0).w;
        let eddy = eddy_size(p);
        let ds = max(0.10 + 0.13 * eddy, r.footprint * t * 1.2);
        if abs(w) <= DRY || abs(w) < 0.06 * level { t += ds * 1.5; continue; }
        let here = detailed(p, uv, w, level, r.footprint * t);
        if here.x > 0.002 {
            let lost = exp(-here.x * ds);
            let seen = steam_glow(p, uv, r.dir, here, level, r.footprint * t);
            (*m).light += seen * (*m).open * (1.0 - lost);
            (*m).open *= lost;
            if (*m).open < 0.95 && (*m).first <= 0.0 { (*m).first = t; }
        }
        t += ds;
    }
    (*m).t = max(t, (*m).t);
}

// Light scattered by clear air at `p`, from one emitter and one lamp chosen at random.
fn lit_air(p: vec3f, dir: vec3f, dice: vec4f) -> vec3f {
    var light = vec3f(0.0);
    var total = 0.0;
    for (var i = 0u; i < frame.emitter_count; i++) { total += luminance(frame.emitters[i].intensity); }
    if total > 0.0 {
        var left = dice.x * total;
        var pick = 0u;
        for (var i = 0u; i < frame.emitter_count; i++) {
            pick = i;
            left -= luminance(frame.emitters[i].intensity);
            if left <= 0.0 { break; }
        }
        let e = frame.emitters[pick];
        let to = e.position - p;
        let r2 = max(dot(to, to), 0.3);
        let share = luminance(e.intensity) / total;
        let seen = emitter_visibility(pick, p, dice.yzw * 2.0 - 1.0) * steam_shadow(pick, p);
        light += e.intensity / share * seen * forward(dot(to, dir) / sqrt(r2), 0.6) / r2;
    }
    if frame.lamp_count > 0u {
        let i = min(u32(dice.w * f32(frame.lamp_count)), frame.lamp_count - 1u);
        let to = frame.lamps[i].position - p;
        let r2 = max(dot(to, to), 0.1);
        light += lamp_beam(i, p) * lamp_visibility(i, p, dice.xy * 2.0 - 1.0) * f32(frame.lamp_count) * forward(dot(to, dir) / sqrt(r2), 0.6) / r2;
    }
    return light;
}

// Steam and air from `a` to `b`. Air samples crowd where the ray passes the fire.
fn part(m: ptr<function, March>, r: Ray, a: f32, b: f32, samples: u32, noise: vec4f) {
    let heart = steam.clusters[2].xyz + vec3f(0.0, 1.0, 0.0);
    let closest = dot(heart - r.origin, r.dir);
    let gap = max(length(r.origin + r.dir * closest - heart), 0.5);
    let far = min(b, AIR_REACH);
    let start_at = atan((a - closest) / gap);
    let to = atan((max(far, a) - closest) / gap);
    if frame.haze > 0.0 && to - start_at > 1e-4 {
        for (var k = 0u; k < samples; k++) {
            let dice = fract(noise + f32(k) * vec4f(0.618, 0.755, 0.570, 0.819));
            let angle = mix(start_at, to, (f32(k) + dice.x) / f32(samples));
            let t = closest + gap * tan(angle);
            walk(m, r, t);
            let span = (to - start_at) / f32(samples) * (gap * gap + (t - closest) * (t - closest)) / gap;
            (*m).light += lit_air(r.origin + r.dir * t, r.dir, dice.yzwx) * frame.haze * span * (*m).open * frame.exposure;
        }
    }
    walk(m, r, b);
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
    let uv = (vec2f(id.xy) + 0.5) / vec2f(n);
    let dir = view_ray(uv);
    var end = SKY;
    if depth > 0.0 { end = min(length(world_from_depth(uv, depth) - frame.camera), SKY); }
    let across = cross_box(frame.camera, dir);
    let footprint = length(view_ray(uv + vec2f(0.0, 1.0 / f32(n.y))) - dir);
    let ray = Ray(frame.camera, dir, across.x, across.y, footprint);
    let split = clamp(fire_split(frame.camera, dir), 0.0, end);
    let noise = pixel_noise(id.xy);
    let first = max(across.x, 0.0) + noise.x * max(0.4, footprint * across.x);

    var front = March(first, vec3f(0.0), 1.0, 0.0, 0u);
    part(&front, ray, 0.0, split, effort.air_samples, noise);
    var back = March(max(front.t, split), vec3f(0.0), 1.0, 0.0, front.steps);
    if front.open > 0.012 { part(&back, ray, split, end, effort.air_samples, noise.yzwx); }
    textureStore(out_front, id.xy, vec4f(min(front.light, vec3f(6.0e4)), select(front.open, 0.0, front.open <= 0.012)));
    textureStore(out_back, id.xy, vec4f(min(back.light, vec3f(6.0e4)), select(back.open, 0.0, back.open <= 0.012)));
    textureStore(out_span, id.xy, vec4f(end, front.first, back.first, 0.0));
}
