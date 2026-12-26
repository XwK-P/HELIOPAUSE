// Counts how many pixels have which brightness, so that the eye can settle on the scene.
//!include frame

@group(1) @binding(0) var lit: texture_2d<f32>;
@group(1) @binding(1) var<storage, read_write> bins: array<atomic<u32>, 256>;    // the whole picture, then its steam
@group(1) @binding(2) var steam_front: texture_2d<f32>;
@group(1) @binding(3) var steam_back: texture_2d<f32>;

// Mirrors `STOPS` and `DARKEST` in src/passes/meter.rs.
const BINS_PER_STOP: f32 = 4.0;
const DARKEST: f32 = -14.0;    // log2 of candela per square meter

fn bin(light: vec3f) -> u32 {
    let b = (log2(max(luminance(light / frame.exposure), 1e-6)) - DARKEST) * BINS_PER_STOP;
    return u32(clamp(b, 0.0, 127.0));
}

@compute @workgroup_size(8, 8)
fn meter_cs(@builtin(global_invocation_id) id: vec3u) {
    let pixel = id.xy * 4u + 2u;
    if any(pixel >= vec2u(frame.size)) { return; }
    atomicAdd(&bins[bin(textureLoad(lit, pixel, 0).rgb)], 1u);
    let at = pixel * textureDimensions(steam_front) / vec2u(frame.size);
    let front = textureLoad(steam_front, at, 0);
    let back = textureLoad(steam_back, at, 0);
    if front.a * back.a < 0.5 { atomicAdd(&bins[128u + bin(front.rgb + front.a * back.rgb)], 1u); }
}
