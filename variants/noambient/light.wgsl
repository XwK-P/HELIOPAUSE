// How the fire and the lamps light a point. Used by surfaces, steam and air alike.
// The including shader declares group 1 bindings `shadow_maps` and `shadow_sampler`.

// Which face of the cube around a light a direction passes through, and where on it.
fn cube_face(d: vec3f) -> vec3f {
    let a = abs(d);
    if a.x >= a.y && a.x >= a.z {
        return vec3f(vec2f(select(-d.z, d.z, d.x > 0.0), -d.y) / a.x, select(1.0, 0.0, d.x > 0.0));
    }
    if a.y >= a.z {
        return vec3f(vec2f(-d.x, select(-d.z, d.z, d.y > 0.0)) / a.y, select(3.0, 2.0, d.y > 0.0));
    }
    return vec3f(vec2f(select(d.x, -d.x, d.z > 0.0), -d.y) / a.z, select(5.0, 4.0, d.z > 0.0));
}

const SHADOW_NEAR: f32 = 0.15;

// Share of emitter `i` seen from `p`. `spread` moves the sampled point within the fire's own size,
// so that averaging over pixels and frames gives soft shadows.
fn emitter_visibility(i: u32, p: vec3f, spread: vec3f) -> f32 {
    let e = frame.emitters[i];
    return shadow_at(i, p - e.position + spread * e.radius);
}

// The same for a point on a surface that faces along `n`. The light comes from direction `l`, whose cosine to `n` is
// `nl`. The sampled point stays on the surface: beside the fire half of them would otherwise lie behind it, in its own
// shadow.
fn surface_visibility(i: u32, p: vec3f, n: vec3f, l: vec3f, nl: f32, spread: vec3f) -> f32 {
    let e = frame.emitters[i];
    let d = p - e.position;
    let along = dot(spread, l);
    let under = dot(d, n);
    let slope = under + (dot(spread, n) - along * nl) * e.radius;
    let onto = select(1.0, clamp(under / slope, 0.5, 1.0), slope < 0.0);
    return shadow_at(i, (d + (spread - l * along) * e.radius) * onto);
}

// Whether light reaches the place `d` away from emitter `i`.
fn shadow_at(i: u32, d: vec3f) -> f32 {
    let f = cube_face(d);
    let along = max(abs(d.x), max(abs(d.y), abs(d.z)));
    let depth = SHADOW_NEAR / max(along - 0.04 - 0.004 * along, SHADOW_NEAR);
    return textureSampleCompareLevel(shadow_maps, shadow_sampler, f.xy * 0.5 + 0.5, i32(frame.emitters[i].shadow + f.z), depth);
}

// Share of lamp `i`'s light in the middle of its beam that goes to a place from which the lamp lies in direction `l`.
fn lamp_share(i: u32, l: vec3f) -> f32 {
    let edge = smoothstep(frame.lamps[i].cos_outer, frame.lamps[i].cos_inner, -dot(l, frame.lamps[i].direction));
    return edge * edge;
}

// Light arriving from lamp `i`, candela per square meter at one meter, before shadow.
fn lamp_beam(i: u32, p: vec3f) -> vec3f {
    return frame.lamps[i].intensity * lamp_share(i, normalize(frame.lamps[i].position - p));
}

fn lamp_visibility(i: u32, p: vec3f, spread: vec2f) -> f32 {
    let q = frame.lamps[i].view_proj * vec4f(p, 1.0);
    if q.w <= 0.0 { return 0.0; }
    let ndc = q.xyz / q.w;
    let uv = vec2f(ndc.x, -ndc.y) * 0.5 + 0.5 + spread * 0.0012;
    return textureSampleCompareLevel(shadow_maps, shadow_sampler, uv, i32(frame.lamps[i].shadow), ndc.z * 1.004 + 0.00002);
}
