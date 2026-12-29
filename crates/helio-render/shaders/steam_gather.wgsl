// Puts the picture of steam and lit air together: the rays that were followed this time, and between them what the
// last pictures showed there, moved along with the cloud and with the camera. A ray is at most three pictures old.
//!include frame

@group(1) @binding(0) var ray_front: texture_2d<f32>;
@group(1) @binding(1) var ray_back: texture_2d<f32>;
@group(1) @binding(2) var ray_span: texture_2d<f32>;
@group(1) @binding(3) var ray_moved: texture_2d<f32>;
@group(1) @binding(4) var air_front: texture_2d<f32>;
@group(1) @binding(5) var air_back: texture_2d<f32>;
@group(1) @binding(6) var old_front: texture_2d<f32>;
@group(1) @binding(7) var old_back: texture_2d<f32>;
@group(1) @binding(8) var old_span: texture_2d<f32>;
@group(1) @binding(9) var old_moved: texture_2d<f32>;
@group(1) @binding(10) var solid_depth: texture_depth_2d;
@group(1) @binding(11) var out_front: texture_storage_2d<rgba16float, write>;
@group(1) @binding(12) var out_back: texture_storage_2d<rgba16float, write>;
@group(1) @binding(13) var out_span: texture_storage_2d<rgba16float, write>;
@group(1) @binding(14) var out_moved: texture_storage_2d<rgba16float, write>;
@group(1) @binding(15) var<uniform> effort: Effort;

struct Effort { steps: u32, scale: u32, spare: vec2u }

const SKY: f32 = 20000.0;

// What one ray brought, or several of them on average.
struct Seen { front: vec4f, back: vec4f, span: vec4f, moved: vec4f }

fn followed(ray: vec2i) -> Seen {
    return Seen(textureLoad(ray_front, ray, 0) + textureLoad(air_front, ray, 0), textureLoad(ray_back, ray, 0) + textureLoad(air_back, ray, 0),
        textureLoad(ray_span, ray, 0), textureLoad(ray_moved, ray, 0));
}

fn earlier(q: vec2i) -> Seen {
    return Seen(textureLoad(old_front, q, 0), textureLoad(old_back, q, 0), textureLoad(old_span, q, 0), textureLoad(old_moved, q, 0));
}

// Where steam begins is taken from the ray that counts most, because 0 stands for none.
struct Sum { all: Seen, total: f32, most: f32 }

fn add(sum: ptr<function, Sum>, s: Seen, w: f32) {
    (*sum).all.front += w * s.front;
    (*sum).all.back += w * s.back;
    (*sum).all.moved += w * s.moved;
    if w > (*sum).most { (*sum).most = w; (*sum).all.span = s.span; }
    (*sum).total += w;
}

fn mean(sum: Sum) -> Seen {
    let k = 1.0 / max(sum.total, 1e-6);
    return Seen(sum.all.front * k, sum.all.back * k, sum.all.span, sum.all.moved * k);
}

fn keep(pixel: vec2i, s: Seen) {
    textureStore(out_front, pixel, s.front);
    textureStore(out_back, pixel, s.back);
    textureStore(out_span, pixel, s.span);
    textureStore(out_moved, pixel, s.moved);
}

// Distance to the solid surface behind this place, as steam_march.wgsl measures it.
fn surface(pixel: vec2i, uv: vec2f) -> f32 {
    let full = vec2i(frame.size);
    let scale = i32(effort.scale);
    var depth = 1.0;
    for (var k = 0; k < scale * scale; k++) {
        depth = min(depth, textureLoad(solid_depth, min(pixel * scale + vec2i(k % scale, k / scale), full - 1), 0));
    }
    if depth <= 0.0 { return SKY; }
    return min(length(world_from_depth(uv, depth) - frame.camera), SKY);
}

// Whether what was seen along a ray toward a surface at `s.span.x` holds for one at `end`: if they are the same, or if
// the steam lies before both.
fn holds(s: Seen, end: f32) -> f32 {
    let same = 1.0 - smoothstep(0.02, 0.08, abs(s.span.x - end) / end);
    let steam_at = s.moved.w / max(s.moved.z, 1e-3);
    return max(same, s.moved.z * (1.0 - smoothstep(0.9, 1.0, steam_at / min(s.span.x, end))));
}

// How far what stands at distance `t` has moved over the picture, for the camera's part.
fn passed(uv: vec2f, t: f32) -> vec2f {
    let q = frame.prev_view_proj * vec4f(frame.camera + view_ray(uv) * t, 1.0);
    return vec2f(q.x / q.w, -q.y / q.w) * 0.5 + 0.5 - uv + vec2f(frame.jitter.x, -frame.jitter.y) * 0.5;
}

const RANGE: f32 = 0.25;

@compute @workgroup_size(8, 8, 1)
fn gather(@builtin(global_invocation_id) id: vec3u) {
    let n = vec2i(textureDimensions(out_front));
    let pixel = vec2i(id.xy);
    if any(pixel >= n) { return; }
    let step = i32(frame.ray_step);
    let off = pixel - vec2i(frame.ray_first);
    if step == 1 || all((off & vec2i(1)) == vec2i(0)) { keep(pixel, followed(off / step)); return; }

    let uv = (vec2f(pixel) + 0.5 + corner_of_block()) / vec2f(n);
    let end = surface(pixel, uv);
    let last = (n - 1 - vec2i(frame.ray_first)) / 2;
    let odd = off & vec2i(1);
    var near = Sum();
    var low = Seen(vec4f(1e9), vec4f(1e9), vec4f(0.0), vec4f(1e9));
    var high = Seen(vec4f(-1e9), vec4f(-1e9), vec4f(0.0), vec4f(-1e9));
    // Beside a followed ray the next two in its line count, and those of the lines beside it only for the range.
    for (var y = odd.y - 1; y <= 1; y++) {
        for (var x = odd.x - 1; x <= 1; x++) {
            let o = vec2i(x, y);
            let s = followed(clamp((off >> vec2u(1u)) + o, vec2i(0), last));
            let good = holds(s, end);
            if good > 0.5 {
                low.front = min(low.front, s.front); high.front = max(high.front, s.front);
                low.back = min(low.back, s.back); high.back = max(high.back, s.back);
                low.moved = min(low.moved, s.moved); high.moved = max(high.moved, s.moved);
            }
            if all((o == vec2i(0)) | (odd == vec2i(1))) { add(&near, s, 0.01 + good); }
        }
    }
    var found = mean(near);
    found.span.x = end;

    // Steam goes its own way, and everything else stands still while the camera moves.
    let cloudy = found.moved.z > 0.02;
    var motion: vec2f;
    if cloudy { motion = found.moved.xy / found.moved.z; } else { motion = passed(uv, end); }
    let before = uv + motion;
    if frame.prev_exposure <= 0.0 || any(before <= vec2f(0.0)) || any(before >= vec2f(1.0)) { keep(pixel, found); return; }
    let at = before * vec2f(n) - 0.5 - frame.ray_corner_before;
    let f = fract(at);
    var old = Sum();
    for (var k = 0; k < 4; k++) {
        let o = vec2i(k & 1, k >> 1);
        let side = mix(1.0 - f, f, vec2f(o));
        let s = earlier(clamp(vec2i(floor(at)) + o, vec2i(0), n - 1));
        add(&old, s, side.x * side.y * holds(s, end));
    }
    if old.total < 0.3 { keep(pixel, found); return; }
    var was = mean(old);
    was.span.x = end;
    let brighter = frame.exposure / frame.prev_exposure * frame.kindled;
    was.front = vec4f(was.front.rgb * brighter, was.front.a);
    was.back = vec4f(was.back.rgb * brighter, was.back.a);
    if low.front.a <= high.front.a {
        let a = RANGE * (high.front - low.front);
        let b = RANGE * (high.back - low.back);
        was.front = clamp(was.front, low.front - a, high.front + a);
        was.back = clamp(was.back, low.back - b, high.back + b);
        was.moved.z = clamp(was.moved.z, low.moved.z, high.moved.z);
    }
    if cloudy { was.moved = vec4f(motion * was.moved.z, was.moved.zw); }
    keep(pixel, was);
}
