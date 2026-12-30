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

// A surface, and how it is seen.
struct Shaded {
    diffuse: vec3f,
    f0: vec3f,          // share of light it mirrors when looked at straight on
    alpha: f32,
    k: f32,             // `alpha` as the term for bumps that hide each other wants it
    nv: f32,            // cosine between the normal and the way to the camera
    seen: f32,          // that term's half for the camera
    wire: bool,         // a pixel or two wide
}

fn shaded(diffuse: vec3f, f0: vec3f, alpha: f32, nv: f32, wire: bool) -> Shaded {
    let k = alpha * 0.5;
    return Shaded(diffuse, f0, alpha, k, nv, 0.25 / (max(nv, 1e-3) * (1.0 - k) + k), wire);
}

// What all lights together leave on the surface. Its own colors are the same for each of them, so they come in once, at
// the end: this is most of what a picture costs.
struct Arrived {
    matt: vec3f,        // illuminance that goes into the surface
    shine: vec3f,       // luminance mirrored in the surface's color,
    pale: vec3f,        // and in no color, at a grazing angle
}

// Adds light of illuminance `light` at right angles that comes from direction `l`: `nl` and `vl` are the cosines
// between it and the normal, and it and the way to the camera. `widen` enlarges the highlight to match the size of the
// source.
fn arrive(sum: ptr<function, Arrived>, s: Shaded, light: vec3f, nl: f32, vl: f32, widen: f32) {
    if s.wire {
        // Averaged over the half of the wire that faces the camera.
        let across = clamp(vl, -1.0, 1.0);
        let turn = acos(across);
        (*sum).matt += light * (0.25 * (sin(turn) + (PI - turn) * across));
        return;
    }
    // The normal of the bump that mirrors the light to the camera lies halfway between the two.
    let half = inverseSqrt(max(2.0 + 2.0 * vl, 1e-8));
    let nh = max((s.nv + nl) * half, 0.0);
    let vh = clamp((1.0 + vl) * half, 0.0, 1.0);
    let a = clamp(s.alpha + widen, 0.002, 1.0);
    let a2 = a * a;
    let d = nh * nh * (a2 - 1.0) + 1.0;
    let area = s.alpha / a;
    let ndf = a2 / (PI * d * d) * area * area;
    let mirrored = ndf * s.seen / (nl * (1.0 - s.k) + s.k) * nl;
    let miss = 1.0 - vh;
    let grazing = miss * miss * miss * miss * miss;
    (*sum).matt += light * ((1.0 - grazing) * nl);
    (*sum).shine += light * ((1.0 - grazing) * mirrored);
    (*sum).pale += light * (grazing * mirrored);
}

// The luminance that all of it gives the surface.
fn left(sum: Arrived, s: Shaded) -> vec3f {
    if s.wire { return (s.diffuse + s.f0) / PI * sum.matt; }
    return s.diffuse / PI * (1.0 - s.f0) * sum.matt + s.f0 * sum.shine + sum.pale;
}

// Light that a surface at `p` facing `n` gets from the air around the fire, as if all the sky held haze that scatters
// like that before the camera. Without it, ground behind a rise would be black under a glowing sky. Fitted to within
// 0.01 to the sum over the sky for four ways of facing. It is so faint that the fire counts as one light.
fn from_lit_air(p: vec3f, n: vec3f) -> vec3f {
    let to = frame.fire_middle.xyz - p;
    let near = inverseSqrt(max(dot(to, to), 0.25));
    return frame.haze * frame.fire_light.rgb * (0.092 * (1.0 + n.y) * exp(1.7 * dot(n, to) * near) * near);
}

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

const LEAST: f32 = 0.001;    // share of the fire's light that is let through steam: with less, nothing is worked out

// The light of the fire and the lamps on the surface `s` at `p`, which faces along `n` and is seen from direction `v`.
fn lit(s: Shaded, p: vec3f, n: vec3f, v: vec3f, noise: vec4f) -> Arrived {
    var sum = Arrived();
    let start = p + n * 0.02;
    let shadows = steam_shadows(p);

    // The parts of the fire are a few meters apart, over which clear air takes less than a thousandth.
    let clear = through_air(distance(p, frame.fire_middle.xyz));
    for (var i = 0u; i < frame.emitter_count; i++) {
        let e = frame.emitters[i];
        let to = e.position - p;
        let square = dot(to, to);
        let l = to * inverseSqrt(square);
        let nl = dot(n, l);
        let r2 = max(square, e.radius * e.radius);
        let near = inverseSqrt(r2);
        let dim = shadows[fire_part(i)];
        if dim < LEAST || (nl <= 0.0 && !s.wire) { continue; }
        let spin = fract(noise.xyz + f32(i) * vec3f(0.618, 0.755, 0.570)) * 2.0 - 1.0;
        let vis = surface_visibility(i, start, n, l, nl, spin);
        if vis <= 0.0 { continue; }
        let light = e.intensity * (vis * dim * clear * near * near);
        arrive(&sum, s, light, nl, dot(v, l), clamp(e.radius * near * 0.5, 0.0, 0.5));
    }
    for (var i = 0u; i < frame.lamp_count; i++) {
        let to = frame.lamps[i].position - p;
        let square = dot(to, to);
        let near = inverseSqrt(square);
        let l = to * near;
        let nl = dot(n, l);
        let beam = frame.lamps[i].intensity * lamp_share(i, l);
        if all(beam <= vec3f(0.0)) || (nl <= 0.0 && !s.wire) { continue; }
        let vis = lamp_visibility(i, start, noise.xy * 2.0 - 1.0);
        let light = beam * (vis * through_air(square * near) * near * near);
        arrive(&sum, s, light, nl, dot(v, l), 0.01);
    }
    return sum;
}

@fragment
fn lighting_fs(in: Fullscreen) -> @location(0) vec4f {
    let pixel = vec2u(in.position.xy);
    let depth = textureLoad(g_depth, pixel, 0);
    if depth <= 0.0 {
        return vec4f(sky_luminance(view_ray(in.uv)) * frame.exposure, 1.0);
    }
    let a = textureLoad(g_albedo, pixel, 0);
    let g = textureLoad(g_shading, pixel, 0);
    let albedo = a.rgb * a.rgb;
    let wet = floor(g.w * 0.5) / 63.0;
    let metallic = g.w - 2.0 * floor(g.w * 0.5);
    let n = oct_decode(g.xy);
    let p = world_from_depth(in.uv, depth);
    let v = normalize(frame.camera - p);
    let wire = g.z < 0.0;
    let rough = max(abs(g.z), 0.03);
    let nv = dot(n, v);
    let s = shaded(albedo * (1.0 - metallic), mix(vec3f(0.04), albedo, metallic), rough * rough, nv, wire);
    let noise = pixel_noise(pixel);
    let sum = lit(s, p, n, v, noise);
    var light = left(sum, s) + s.diffuse / PI * from_lit_air(p, n);
    var mirror_light = vec3f(0.0);
    if wet > 0.0 && frame.mirror < 0.5 && n.y > 0.8 {
        let facing = clamp(nv, 0.0, 1.0);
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
