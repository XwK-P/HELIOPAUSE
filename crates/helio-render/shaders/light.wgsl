// How the fire, the lamps and the moon light a point. Used by surfaces, steam and air alike.
// The including shader declares group 1 bindings `shadow_maps` and `shadow_sampler`.

fn fire_part(emitter: u32) -> u32 {
    return select(emitter - 6u, emitter / 4u, emitter < 8u);
}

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
    let d = p - e.position + spread * e.radius;
    let f = cube_face(d);
    let along = max(abs(d.x), max(abs(d.y), abs(d.z)));
    let depth = SHADOW_NEAR / max(along - 0.04 - 0.004 * along, SHADOW_NEAR);
    return textureSampleCompareLevel(shadow_maps, shadow_sampler, f.xy * 0.5 + 0.5, i32(e.shadow + f.z), depth);
}

// Light arriving from lamp `i`, candela per square meter at one meter, before shadow.
fn lamp_beam(i: u32, p: vec3f) -> vec3f {
    let l = frame.lamps[i];
    let d = p - l.position;
    let c = dot(normalize(d), l.direction);
    let edge = smoothstep(l.cos_outer, l.cos_inner, c);
    return l.intensity * edge * edge;
}

fn lamp_visibility(i: u32, p: vec3f, spread: vec2f) -> f32 {
    let l = frame.lamps[i];
    let q = l.view_proj * vec4f(p, 1.0);
    if q.w <= 0.0 { return 0.0; }
    let ndc = q.xyz / q.w;
    let uv = vec2f(ndc.x, -ndc.y) * 0.5 + 0.5 + spread * 0.0012;
    return textureSampleCompareLevel(shadow_maps, shadow_sampler, uv, i32(l.shadow), ndc.z * 1.004 + 0.00002);
}
