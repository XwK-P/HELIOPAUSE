// Makes the tile of billow noise once at load, and its smaller copies.
// Each channel is round lumps with sharp creases between them, at 1, 2, 4 and 8 times the density.
//!include noise

@group(0) @binding(0) var out_noise: texture_storage_3d<rgba8unorm, write>;
@group(0) @binding(1) var finer: texture_3d<f32>;

const LUMPS: i32 = 5;

fn feature(cell: vec3i, period: i32) -> vec3f {
    let c = ((cell % period) + period) % period + vec3i(period * 37);
    return vec3f(hash3(c), hash3(c + vec3i(157, 0, 0)), hash3(c + vec3i(0, 311, 0)));
}

// 1 at the middle of a lump, 0 in the creases. Repeats after `period` cells.
fn lumps(p: vec3f, period: i32) -> f32 {
    let base = vec3i(floor(p));
    let f = fract(p);
    var near = 8.0;
    for (var i = 0; i < 27; i++) {
        let o = vec3i(i % 3, (i / 3) % 3, i / 9) - 1;
        let d = vec3f(o) + feature(base + o, period) - f;
        near = min(near, dot(d, d));
    }
    return 1.0 - clamp(sqrt(near), 0.0, 1.0);
}

@compute @workgroup_size(4, 4, 4)
fn make_noise(@builtin(global_invocation_id) id: vec3u) {
    let size = vec3f(textureDimensions(out_noise));
    let p = (vec3f(id) + 0.5) / size;
    var v = vec4f(0.0);
    for (var k = 0; k < 4; k++) {
        let period = LUMPS << u32(k);
        let q = p * f32(period);
        // The next finer lumps sit on these, as billows sit on billows.
        v[k] = lumps(q, period) * 0.75 + lumps(q * 2.0 + 0.37, period * 2) * 0.25;
    }
    textureStore(out_noise, id, v);
}

@compute @workgroup_size(4, 4, 4)
fn shrink(@builtin(global_invocation_id) id: vec3u) {
    var sum = vec4f(0.0);
    for (var k = 0u; k < 8u; k++) {
        sum += textureLoad(finer, id * 2u + vec3u(k & 1u, (k >> 1u) & 1u, k >> 2u), 0);
    }
    textureStore(out_noise, id, sum * 0.125);
}
