// Lays one part of the steam over the picture. The blend state multiplies what is there by alpha.
//!include frame
//!include fullscreen

@group(1) @binding(0) var lit_front: texture_2d<f32>;
@group(1) @binding(1) var lit_back: texture_2d<f32>;
@group(1) @binding(2) var part_span: texture_2d<f32>;
@group(1) @binding(3) var solid_depth: texture_depth_2d;

const SKY: f32 = 20000.0;

// Nearby rays that end on the same surface count most. `behind` picks the part beyond the fire.
fn composite(in: Fullscreen, layer: texture_2d<f32>, behind: bool) -> vec4f {
    let n = vec2i(textureDimensions(layer));
    let depth = textureLoad(solid_depth, vec2i(in.position.xy), 0);
    var far = SKY;
    if depth > 0.0 { far = min(length(world_from_depth(in.uv, depth) - frame.camera), SKY); }
    let at = in.uv * vec2f(n) - 0.5 - frame.ray_corner;
    let base = vec2i(floor(at));
    let f = at - floor(at);
    var sum = vec4f(0.0);
    var total = 0.0;
    for (var k = 0; k < 4; k++) {
        let o = vec2i(k & 1, k >> 1);
        let q = clamp(base + o, vec2i(0), n - 1);
        let s = textureLoad(part_span, q, 0);
        let side = mix(1.0 - f, f, vec2f(o));
        var c = textureLoad(layer, q, 0);
        let start = select(s.y, s.z, behind);
        // Where a ray ends counts for as much as can be seen of it through the steam before both.
        let seen = select(1.0, c.a, start > 0.0 && start < min(far, s.x));
        let w = (side.x * side.y + 0.002) / (0.02 + seen * abs(s.x - far) / far);
        // A thin beam in front of the steam must not be covered by what lies behind it.
        if far < s.x * 0.97 && start > 0.0 {
            let share = smoothstep(start - 0.5, start + 3.0, far);
            c = vec4f(c.rgb * share, mix(1.0, c.a, share));
        }
        sum += c * w;
        total += w;
    }
    return sum / total;
}

@fragment
fn composite_back_fs(in: Fullscreen) -> @location(0) vec4f { return composite(in, lit_back, true); }

@fragment
fn composite_front_fs(in: Fullscreen) -> @location(0) vec4f { return composite(in, lit_front, false); }
