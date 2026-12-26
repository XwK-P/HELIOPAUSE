// Counts how much of the picture has which brightness, so that the eye can settle on the scene.
//!include frame

@group(1) @binding(0) var lit: texture_2d<f32>;
@group(1) @binding(1) var<storage, read_write> bins: array<atomic<u32>, 128>;

// Mirrors the constants of the same names in src/passes/meter.rs.
const BINS_PER_STOP: f32 = 4.0;
const DARKEST: f32 = -14.0;    // log2 of candela per square meter

// Each sample is the mean of 2 by 2 pixels, so that no light is missed.
@compute @workgroup_size(8, 8)
fn meter_cs(@builtin(global_invocation_id) id: vec3u) {
    let corner = vec2f(id.xy * 2u + 1u);
    if any(corner >= frame.size) { return; }
    let c = textureSampleLevel(lit, linear_clamp, corner / frame.size, 0.0).rgb / frame.exposure;
    let b = (log2(max(luminance(c), 1e-6)) - DARKEST) * BINS_PER_STOP;
    atomicAdd(&bins[u32(clamp(b, 0.0, 127.0))], 1u);
}
