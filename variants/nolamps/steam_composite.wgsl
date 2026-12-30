// What the few view rays through the steam found, brought back to every pixel.
// The including shader includes frame.

@group(2) @binding(0) var lit_front: texture_2d<f32>;
@group(2) @binding(1) var lit_back: texture_2d<f32>;
@group(2) @binding(2) var part_span: texture_2d<f32>;

// The two parts of the steam and the lit air: the light each sends, and the share of the light behind it that it lets
// through.
struct Around { front: vec4f, back: vec4f }

struct Sum { total: vec4f, weight: f32 }

// Adds what a ray that ends at `end` found of one part to what the pixel shows, whose surface is `far` away.
// Nearby rays that end on the same surface count most.
fn add_ray(sum: ptr<function, Sum>, ray: vec4f, start: f32, end: f32, far: f32, beside: f32) {
    var c = ray;
    // Where a ray ends counts for as much as can be seen of it through the steam before both.
    let seen = select(1.0, c.a, start > 0.0 && start < min(far, end));
    let w = beside / (0.02 + seen * abs(end - far) / far);
    // A thin beam in front of the steam must not be covered by what lies behind it.
    if far < end * 0.97 && start > 0.0 {
        let share = smoothstep(start - 0.5, start + 3.0, far);
        c = vec4f(c.rgb * share, mix(1.0, c.a, share));
    }
    (*sum).total += c * w;
    (*sum).weight += w;
}

// Both parts at `uv`, in front of a surface `far` away.
fn steam_around(uv: vec2f, far: f32) -> Around {
    let n = vec2i(textureDimensions(part_span));
    let at = uv * vec2f(n) - 0.5 - frame.ray_corner;
    let base = vec2i(floor(at));
    let f = at - floor(at);
    var front = Sum();
    var back = Sum();
    for (var k = 0; k < 4; k++) {
        let o = vec2i(k & 1, k >> 1);
        let q = clamp(base + o, vec2i(0), n - 1);
        let span = textureLoad(part_span, q, 0);
        let side = mix(1.0 - f, f, vec2f(o));
        let beside = side.x * side.y + 0.002;
        add_ray(&front, textureLoad(lit_front, q, 0), span.y, span.x, far, beside);
        add_ray(&back, textureLoad(lit_back, q, 0), span.z, span.x, far, beside);
    }
    return Around(front.total / front.weight, back.total / back.weight);
}
