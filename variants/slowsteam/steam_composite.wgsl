// What the few view rays through the steam found, brought back to every pixel.
// The including shader includes frame.

@group(2) @binding(0) var lit_front: texture_2d<f32>;
@group(2) @binding(1) var lit_back: texture_2d<f32>;
@group(2) @binding(2) var part_span: texture_2d<f32>;   // where a ray ends, where its steam begins in both parts, and where half of the light is gone

// The two parts of the steam and the lit air: the light each sends, and the share of the light behind it that it lets
// through.
struct Around { front: vec4f, back: vec4f }

struct Sum { total: vec4f, weight: f32 }

// The share of the light from `d` away that gets through a part which lets `open` through as a whole.
fn open_to(d: f32, open: f32, start: f32, half: f32) -> f32 {
    if start <= 0.0 || d <= start - 0.5 { return 1.0; }
    // Where the steam hides much, it is known how soon. Of thin steam nobody knows where along the ray it is.
    if open < 0.5 && half > start { return max(exp2(-max(d - start, 0.0) / max(half - start, 0.02)), open); }
    return mix(1.0, open, smoothstep(start - 0.5, start + 3.0, d));
}

// Adds what a ray that ends at `end` found of one part to what the pixel shows, whose surface is `far` away.
// Nearby rays that end on the same surface count most. Gives back how well the ray fits.
fn add_ray(sum: ptr<function, Sum>, ray: vec4f, start: f32, half: f32, end: f32, far: f32, beside: f32) -> f32 {
    var c = ray;
    // Where a ray ends counts for as much as can be seen of it through the steam well before both.
    let apart = open_to(min(far, end) - 0.5, c.a, start, half) * abs(end - far) / far;
    let w = beside / (0.02 + apart);
    // A thin beam in front of the steam must not be covered by what lies behind it.
    if far < end * 0.97 && start > 0.0 {
        let open = open_to(far, c.a, start, half);
        c = vec4f(c.rgb * (1.0 - open) / max(1.0 - c.a, 1e-3), open);
    }
    (*sum).total += c * w;
    (*sum).weight += w;
    return beside * (1.0 - smoothstep(0.03, 0.1, apart));
}

// Both parts at `uv`, in front of a surface `far` away.
fn steam_around(uv: vec2f, far: f32) -> Around {
    // Mostly the four nearest rays all end where the pixel's surface lies, and the mean of the four is right.
    let middle = uv - frame.ray_corner / vec2f(textureDimensions(part_span));
    let ends = abs(textureGather(0, part_span, linear_clamp, middle) - far);
    if max(max(ends.x, ends.y), max(ends.z, ends.w)) < -SAME * far {
        return Around(textureSampleLevel(lit_front, linear_clamp, middle, 0.0), textureSampleLevel(lit_back, linear_clamp, middle, 0.0));
    }
    let last = vec2i(textureDimensions(part_span)) - 1;
    let at = uv * vec2f(textureDimensions(part_span)) - 0.5 - frame.ray_corner;
    let base = vec2i(floor(at));
    let f = at - floor(at);
    var front = Sum();
    var back = Sum();
    var fits = 0.0;
    for (var k = 0; k < 4; k++) {
        let o = vec2i(k & 1, k >> 1);
        let side = 1.0 - abs(vec2f(o) - f);
        fits += take_ray(&front, &back, clamp(base + o, vec2i(0), last), far, side.x * side.y + 0.002);
    }
    // Where none of the four nearest rays ends near the pixel's surface, the twelve around those are asked as well.
    if fits <= 0.05 {
        for (var k = 0; k < 12; k++) {
            let o = RING[k];
            let side = max(1.0 - 0.5 * abs(vec2f(o) - f), vec2f(0.0));
            take_ray(&front, &back, clamp(base + o, vec2i(0), last), far, 0.3 * side.x * side.y + 0.002);
        }
    }
    return Around(front.total / front.weight, back.total / back.weight);
}
const SAME: f32 = 0.03;     // share of the distance. Tuned by judgment
const RING = array<vec2i, 12>(
    vec2i(-1, -1), vec2i(0, -1), vec2i(1, -1), vec2i(2, -1), vec2i(-1, 0), vec2i(2, 0),
    vec2i(-1, 1), vec2i(2, 1), vec2i(-1, 2), vec2i(0, 2), vec2i(1, 2), vec2i(2, 2));

// Adds both parts of the ray `q`. Gives back how well it fits.
fn take_ray(front: ptr<function, Sum>, back: ptr<function, Sum>, q: vec2i, far: f32, beside: f32) -> f32 {
    let span = textureLoad(part_span, q, 0);
    let before = add_ray(front, textureLoad(lit_front, q, 0), span.y, span.w, span.x, far, beside);
    return min(before, add_ray(back, textureLoad(lit_back, q, 0), span.z, span.w, span.x, far, beside));
}
