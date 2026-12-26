// From light to screen: a filmic curve that lets bright color run toward white, as film does.
//!include frame
//!include fullscreen

@group(1) @binding(0) var hdr: texture_2d<f32>;

// Our own fit of the AgX look (log encoding, sigmoid contrast), which keeps orange fire orange
// longer than a curve per channel does.
fn film(color: vec3f) -> vec3f {
    let inset = mat3x3f(0.842479, 0.0423282, 0.0423756, 0.0784336, 0.878469, 0.0784336, 0.0792237, 0.0791661, 0.879143);
    let outset = mat3x3f(1.19688, -0.0528969, -0.0529716, -0.0980209, 1.15190, -0.0980434, -0.0990297, -0.0989612, 1.15107);
    let v = clamp((log2(max(inset * color, vec3f(1e-10))) + 12.47393) / 16.5, vec3f(0.0), vec3f(1.0));
    let v2 = v * v;
    let v4 = v2 * v2;
    let c = 15.5 * v4 * v2 - 40.14 * v4 * v + 31.96 * v4 - 6.868 * v2 * v + 0.4298 * v2 + 0.1191 * v - 0.00232;
    return pow(max(outset * c, vec3f(0.0)), vec3f(2.2));
}

@fragment
fn output_fs(in: Fullscreen) -> @location(0) vec4f {
    let c = textureSampleLevel(hdr, nearest_clamp, in.uv, 0.0).rgb;
    let grain = (pixel_noise(vec2u(in.position.xy)).x - 0.5) / 255.0;
    return vec4f(film(c) + grain, 1.0);
}
