// Lights every visible surface.
//!include frame
//!include fullscreen
//!include sky
//!include steam_read

@group(1) @binding(0) var g_albedo: texture_2d<f32>;
@group(1) @binding(1) var g_shading: texture_2d<f32>;
@group(1) @binding(2) var g_depth: texture_depth_2d;
@group(1) @binding(3) var shadow_maps: texture_depth_2d_array;
@group(1) @binding(4) var shadow_sampler: sampler_comparison;
@group(1) @binding(5) var reflected: texture_2d<f32>;
@group(1) @binding(6) var bounce_r: texture_3d<f32>;
@group(1) @binding(7) var bounce_g: texture_3d<f32>;
@group(1) @binding(8) var bounce_b: texture_3d<f32>;
//!include light
//!include bounce

fn oct_decode(e: vec2f) -> vec3f {
    var n = vec3f(e, 1.0 - abs(e.x) - abs(e.y));
    let t = max(-n.z, 0.0);
    n.x += select(t, -t, n.x >= 0.0);
    n.y += select(t, -t, n.y >= 0.0);
    return normalize(n);
}

struct Shaded { diffuse: vec3f, f0: vec3f, alpha: f32 }

// Light reflected toward `v` from direction `l`, for one unit of illuminance at right angles.
// `widen` enlarges the highlight to match the size of the source.
fn brdf(s: Shaded, n: vec3f, v: vec3f, l: vec3f, widen: f32) -> vec3f {
    let h = normalize(v + l);
    let nl = max(dot(n, l), 0.0);
    let nv = max(dot(n, v), 1e-3);
    let nh = max(dot(n, h), 0.0);
    let vh = clamp(dot(v, h), 0.0, 1.0);
    let a = clamp(s.alpha + widen, 0.002, 1.0);
    let a2 = a * a;
    let d = nh * nh * (a2 - 1.0) + 1.0;
    let area = s.alpha / a;
    let ndf = a2 / (PI * d * d) * area * area;
    let k = s.alpha * 0.5;
    let vis = 0.25 / ((nl * (1.0 - k) + k) * (nv * (1.0 - k) + k));
    let fresnel = s.f0 + (1.0 - s.f0) * pow(1.0 - vh, 5.0);
    return (s.diffuse / PI * (1.0 - fresnel) + fresnel * ndf * vis) * nl;
}

// The same for a wire a pixel or two wide, averaged over the half of it that faces `v`. The light comes at angle `turn`.
fn wire_brdf(s: Shaded, v: vec3f, l: vec3f) -> vec3f {
    let across = clamp(dot(v, l), -1.0, 1.0);
    let turn = acos(across);
    return (s.diffuse + s.f0) / PI * (0.25 * (sin(turn) + (PI - turn) * across));
}

// Light that a surface facing `n` gets from the air around a light in direction `l`, as if all the sky held haze
// that scatters like that before the camera. Times haze and intensity, over the distance. Without it, ground behind
// a rise would be black under a glowing sky. Fitted to within 0.01 to the sum over the sky for four ways of facing.
fn from_lit_air(n: vec3f, l: vec3f) -> f32 { return 0.092 * (1.0 + n.y) * exp(1.7 * dot(n, l)); }

// What standing water shows. The film of water is never quite flat, so each frame looks along a
// slightly different normal, and the average is a broad, broken streak.
fn wet_reflection(p: vec3f, v: vec3f, n: vec3f, rough: f32, noise: vec4f) -> vec3f {
    let a = rough * rough;
    let tilt = a * sqrt(noise.z / (1.0 - 0.95 * noise.z));
    let spin = noise.w * 2.0 * PI;
    let h = normalize(n + vec3f(cos(spin), 0.0, sin(spin)) * tilt);
    var r = reflect(-v, h);
    r.y = max(r.y, 0.01);
    // Most of what is worth reflecting stands around the stand's foot.
    let far = clamp(distance(p, frame.impact), 3.0, 400.0);
    let hit = p + r * far;
    let q = frame.reflected_from * vec4f(hit.x, -hit.y, hit.z, 1.0);
    if q.w <= 0.0 { return vec3f(0.0); }
    let uv = vec2f(q.x, -q.y) / q.w * 0.5 + 0.5;
    let inside = smoothstep(vec2f(-0.05), vec2f(0.0), uv) * smoothstep(vec2f(1.05), vec2f(1.0), uv);
    let c = textureSampleLevel(reflected, linear_clamp, uv, 0.0).rgb * (frame.reflected * inside.x * inside.y);
    return c / (1.0 + max(c.r, max(c.g, c.b)) * 0.02);
}

@fragment
fn lighting_fs(in: Fullscreen) -> @location(0) vec4f {
    let pixel = vec2u(in.position.xy);
    let depth = textureLoad(g_depth, pixel, 0);
    if depth <= 0.0 {
        return vec4f(sky_luminance(view_ray(in.uv)) * frame.exposure, 1.0);
    }
    let a = textureLoad(g_albedo, pixel, 0);
    if a.w >= 0.0 { return vec4f(a.rgb * 0.05, 1.0); }
    let g = textureLoad(g_shading, pixel, 0);
    let albedo = a.rgb * a.rgb;
    let wet = floor(g.w * 0.5) / 63.0;
    let metallic = g.w - 2.0 * floor(g.w * 0.5);
    let n = oct_decode(g.xy);
    let p = world_from_depth(in.uv, depth);
    let v = normalize(frame.camera - p);
    let wire = g.z < 0.0;
    let rough = max(abs(g.z), 0.03);
    let s = Shaded(albedo * (1.0 - metallic), mix(vec3f(0.04), albedo, metallic), rough * rough);
    let noise = pixel_noise(pixel);
    let start = p + n * 0.02;
    let shadows = steam_shadows(p);

    var light = vec3f(0.0);
    var mirror_light = vec3f(0.0);
    for (var i = 0u; i < frame.emitter_count; i++) {
        let e = frame.emitters[i];
        let to = e.position - p;
        let r2 = max(dot(to, to), e.radius * e.radius);
        let l = normalize(to);
        light += s.diffuse / PI * e.intensity * (frame.haze * from_lit_air(n, l) / sqrt(r2));
        if dot(n, l) <= 0.0 && !wire { continue; }
        let spin = fract(noise + f32(i) * vec4f(0.618, 0.755, 0.570, 0.819));
        let vis = surface_visibility(i, start, n, spin.xyz * 2.0 - 1.0);
        let reflects = select(brdf(s, n, v, l, clamp(e.radius / sqrt(r2) * 0.5, 0.0, 0.5)), wire_brdf(s, v, l), wire);
        light += reflects * e.intensity * (vis * shadows[fire_part(i)] * through_air(sqrt(r2)) / r2);
    }
    for (var i = 0u; i < frame.lamp_count; i++) {
        let to = frame.lamps[i].position - p;
        let beam = lamp_beam(i, p);
        if beam.x + beam.y <= 0.0 { continue; }
        let vis = lamp_visibility(i, start, noise.xy * 2.0 - 1.0);
        light += select(brdf(s, n, v, normalize(to), 0.01), wire_brdf(s, v, normalize(to)), wire) * beam * (vis * through_air(length(to)) / dot(to, to));
    }
    if wet > 0.0 && frame.mirror < 0.5 && n.y > 0.8 {
        let facing = clamp(dot(n, v), 0.0, 1.0);
        let shine = 0.02 + 0.98 * pow(1.0 - facing, 5.0);
        mirror_light = wet_reflection(p, v, n, rough, noise) * (shine * wet);
    }
    let indirect = bounced(p, n) * (s.diffuse + s.f0 * 0.6) / PI;
    light += s.diffuse / PI * steam_ambient(p, n);
    light += s.diffuse / PI * frame.sky_light * (0.5 + 0.5 * n.y);
    let glow = (exp2(a.w * GLOW_STEPS) - 1.0) * albedo;
    // The mirrored picture has already lost light to the air all the way to the camera.
    let shown = ((light + glow) * frame.exposure + indirect) * through_air(distance(frame.camera, p)) + mirror_light;
    return vec4f(within_range(shown), 1.0);
}
