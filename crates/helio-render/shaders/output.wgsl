// From light to screen, once: glare, the eye's night vision, a curve like film's.
//!include frame
//!include fullscreen

@group(1) @binding(0) var hdr: texture_2d<f32>;
@group(1) @binding(1) var veil: texture_2d<f32>;

// Share of light the eye scatters into the veil (docs/direction, night engine firing, 4.8).
const VEIL: f32 = 0.10;

// Our own fit of the AgX look (log encoding, sigmoid contrast): a hot source goes white in the middle
// and keeps its color at the edge.
fn film(color: vec3f) -> vec3f {
    let inset = mat3x3f(0.842479, 0.0423282, 0.0423756, 0.0784336, 0.878469, 0.0784336, 0.0792237, 0.0791661, 0.879143);
    let outset = mat3x3f(1.19688, -0.0528969, -0.0529716, -0.0980209, 1.15190, -0.0980434, -0.0990297, -0.0989612, 1.15107);
    let v = clamp((log2(max(inset * color, vec3f(1e-10))) + 12.47393) / 16.5, vec3f(0.0), vec3f(1.0));
    let v2 = v * v;
    let v4 = v2 * v2;
    var c = 15.5 * v4 * v2 - 40.14 * v4 * v + 31.96 * v4 - 6.868 * v2 * v + 0.4298 * v2 + 0.1191 * v - 0.00232;
    // Deeper shadows and fuller color than the plain curve.
    c = pow(max(c, vec3f(0.0)), vec3f(1.18));
    c = mix(vec3f(luminance(c)), c, 1.28);
    return pow(max(outset * c, vec3f(0.0)), vec3f(2.2));
}

// In very dim light the eye sees no color and is more sensitive to blue.
fn night_vision(c: vec3f) -> vec3f {
    let real = luminance(c) / frame.exposure;
    let day = smoothstep(-2.0, 0.5, log2(max(real, 1e-7)) / 3.3219);
    let rod = dot(c, vec3f(0.08, 0.60, 0.42));
    return mix(rod * vec3f(0.82, 1.0, 1.06), c, day);
}

fn sharpened(uv: vec2f) -> vec3f {
    let t = 1.0 / vec2f(textureDimensions(hdr));
    let c = textureSampleLevel(hdr, linear_clamp, uv, 0.0).rgb;
    let a = textureSampleLevel(hdr, linear_clamp, uv + vec2f(t.x, 0.0), 0.0).rgb;
    let b = textureSampleLevel(hdr, linear_clamp, uv - vec2f(t.x, 0.0), 0.0).rgb;
    let d = textureSampleLevel(hdr, linear_clamp, uv + vec2f(0.0, t.y), 0.0).rgb;
    let e = textureSampleLevel(hdr, linear_clamp, uv - vec2f(0.0, t.y), 0.0).rgb;
    let low = min(c, min(min(a, b), min(d, e)));
    let high = max(c, max(max(a, b), max(d, e)));
    return clamp(c + (c - 0.25 * (a + b + d + e)) * 0.35, low, high);
}

@fragment
fn output_fs(in: Fullscreen) -> @location(0) vec4f {
    let c = mix(sharpened(in.uv), textureSampleLevel(veil, linear_clamp, in.uv, 0.0).rgb, VEIL);
    let dither = (pixel_noise(vec2u(in.position.xy)).x - 0.5) / 255.0;
    return vec4f(film(night_vision(c)) + dither, 1.0);
}
