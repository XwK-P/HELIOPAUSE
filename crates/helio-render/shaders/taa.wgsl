// Averages each pixel with what it showed in the last frames, following the camera's motion and the steam's.
// Alpha remembers for a few frames how much of the pixel was steam.
//!include frame
//!include fullscreen

@group(1) @binding(0) var lit: texture_2d<f32>;
@group(1) @binding(1) var history: texture_2d<f32>;
@group(1) @binding(2) var scene_depth: texture_depth_2d;
@group(1) @binding(3) var steam_moved: texture_2d<f32>;

fn to_ycocg(c: vec3f) -> vec3f {
    return vec3f(0.25 * c.r + 0.5 * c.g + 0.25 * c.b, 0.5 * c.r - 0.5 * c.b, -0.25 * c.r + 0.5 * c.g - 0.25 * c.b);
}
fn from_ycocg(c: vec3f) -> vec3f {
    let t = c.x - c.z;
    return vec3f(t + c.y, c.x + c.z, t - c.y);
}
// Compresses very bright pixels, so that one spark doesn't dominate an average and edges of a flame stay soft.
const SQUEEZE_FROM: f32 = 2.0;    // in stored light, 16 times the screen's white
fn squeeze(color: vec3f) -> vec3f {
    let c = min(color, vec3f(6e4));    // a value past the range of the image would spread as not-a-number
    return c / (SQUEEZE_FROM + max(c.r, max(c.g, c.b)));
}
fn release(c: vec3f) -> vec3f { return c * SQUEEZE_FROM / max(1.0 - max(c.r, max(c.g, c.b)), 1e-3); }

// Where this pixel's content was in the last frame. What was drawn this time is shifted by the jitter.
fn previous_uv(uv: vec2f, depth: f32) -> vec2f {
    let clip = vec4f(vec2f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0) + frame.jitter, max(depth, 1e-7), 1.0);
    let w = frame.inv_view_proj * clip;
    let q = frame.prev_view_proj * vec4f(w.xyz / w.w, 1.0);
    return vec2f(q.x / q.w, -q.y / q.w) * 0.5 + 0.5;
}

// Bicubic with five reads, sharper than bilinear so that repeated averaging doesn't blur.
fn history_at(uv: vec2f) -> vec3f {
    let p = uv * frame.size;
    let c = floor(p - 0.5) + 0.5;
    let f = p - c;
    let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
    let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
    let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
    let w3 = f * f * (-0.5 + 0.5 * f);
    let w12 = w1 + w2;
    let t0 = (c - 1.0) / frame.size;
    let t3 = (c + 2.0) / frame.size;
    let t12 = (c + w2 / w12) / frame.size;
    var s = textureSampleLevel(history, linear_clamp, vec2f(t12.x, t0.y), 0.0).rgb * (w12.x * w0.y);
    s += textureSampleLevel(history, linear_clamp, vec2f(t0.x, t12.y), 0.0).rgb * (w0.x * w12.y);
    s += textureSampleLevel(history, linear_clamp, t12, 0.0).rgb * (w12.x * w12.y);
    s += textureSampleLevel(history, linear_clamp, vec2f(t3.x, t12.y), 0.0).rgb * (w3.x * w12.y);
    s += textureSampleLevel(history, linear_clamp, vec2f(t12.x, t3.y), 0.0).rgb * (w12.x * w3.y);
    let total = w12.x * w0.y + w0.x * w12.y + w12.x * w12.y + w3.x * w12.y + w12.x * w3.y;
    return max(s / total, vec3f(0.0));
}

// How much of the picture around `uv` is steam. Its rays pass another corner of their block every time, so at the
// cloud's edge a single one says yes and no by turns, and the edge would never be averaged.
fn steam_share(uv: vec2f) -> f32 {
    let step = 1.0 / vec2f(textureDimensions(steam_moved));
    let at = uv - frame.ray_corner * step;
    var sum = 0.0;
    for (var k = 0; k < 4; k++) {
        let o = vec2f(f32(k & 1), f32(k >> 1)) * 2.0 - 1.0;
        sum += textureSampleLevel(steam_moved, linear_clamp, at + o * step, 0.0).z;
    }
    return 0.25 * sum;
}

// How the steam at `uv` or beside it has moved, how much of it there is, and how far away. What stands behind a
// cloud's edge goes along with it, or the edge would be averaged with places it has never been.
fn steam_nearby(uv: vec2f) -> vec4f {
    let step = 1.0 / vec2f(textureDimensions(steam_moved));
    let at = uv - frame.ray_corner * step;
    var most = textureSampleLevel(steam_moved, linear_clamp, at, 0.0);
    for (var k = 0; k < 4; k++) {
        let o = vec2f(f32(k & 1), f32(k >> 1)) * 2.0 - 1.0;
        let beside = textureSampleLevel(steam_moved, linear_clamp, at + o * step, 0.0);
        if beside.z > most.z { most = beside; }
    }
    return most;
}

// What nine looks around a pixel find in the newest frame.
struct Around { sum: vec3f, squares: vec3f }

fn look(around: ptr<function, Around>, at: vec2i) -> vec3f {
    let c = to_ycocg(squeeze(textureLoad(lit, clamp(at, vec2i(0), vec2i(frame.size) - 1), 0).rgb));
    (*around).sum += c;
    (*around).squares += c * c;
    return c;
}

const STILL_RANGE: f32 = 3.0;     // standard deviations
const STILL_TRUST: f32 = 0.75;
// Pixels from one look around a pixel of the cloud to the next. With the pixels per ray, 2 or 4, each pixel of a ray's
// block would find another answer, and the blocks would show. Tuned by judgment.
const APART: i32 = 3;
const STIRRED_BLEND: f32 = 0.6;   // share of the newest frame while the light jumps

@fragment
fn taa_fs(in: Fullscreen) -> @location(0) vec4f {
    let pixel = vec2i(in.position.xy);
    var around = Around();
    var weight = 0.0;
    var closest = 0.0;
    var now = vec3f(0.0);
    for (var k = 0; k < 9; k++) {
        let o = vec2i(k % 3, k / 3) - 1;
        let c = look(&around, pixel + o);
        // Undo this frame's sub-pixel shift, so that a still picture stays put.
        let d = vec2f(o) - vec2f(frame.jitter.x, -frame.jitter.y) * 0.5 * frame.size;
        let w = exp(-2.2 * dot(d, d));
        now += c * w;
        weight += w;
        closest = max(closest, textureLoad(scene_depth, clamp(pixel + o, vec2i(0), vec2i(frame.size) - 1), 0));
    }
    now /= weight;
    var before = previous_uv(in.uv, closest);
    let steam = steam_nearby(in.uv);
    // A wire in front of the cloud stays where it is while the cloud drifts by behind it.
    let in_front = closest > 0.0 && length(world_from_depth(in.uv, closest) - frame.camera) * steam.z < steam.w;
    let cloudy = steam.z > 0.5 && !in_front;
    if cloudy { before = in.uv + steam.xy / steam.z; }
    // Where one ray through the steam covers several pixels, those beside a pixel show no more than it does itself. What
    // the cloud looks like around there takes a wider look, or each picture's few rays would stand alone as grain.
    let coarse = cloudy && f32(textureDimensions(steam_moved).x) < 0.75 * frame.size.x;
    if coarse {
        for (var k = 0; k < 9; k++) { look(&around, pixel + (vec2i(k % 3, k / 3) - 1) * APART); }
    }
    let looks = select(9.0, 18.0, coarse);
    let mean = around.sum / looks;
    let spread = sqrt(max(around.squares / looks - mean * mean, vec3f(0.0)));
    let known = frame.prev_exposure > 0.0 && all(before > vec2f(0.0)) && all(before < vec2f(1.0));
    if !known { return vec4f(release(from_ycocg(now)), steam.z); }
    // Where the light jumps with the fire's, the last pictures are brought nearer to the new light and count for less,
    // or a dark ring of the old one would stay around everything that stands before the sky.
    var last_seen = vec3f(0.0);
    // Such a cloud has nothing that needs the sharper look back.
    if coarse { last_seen = textureSampleLevel(history, linear_clamp, before, 0.0).rgb; } else { last_seen = history_at(before); }
    last_seen *= frame.exposure / frame.prev_exposure;
    let most = clamp(frame.kindled, 0.5, 2.0);
    let grown = clamp(luminance(release(from_ycocg(mean))) / max(luminance(last_seen), 1e-9), min(most, 1.0), max(most, 1.0));
    let old = to_ycocg(squeeze(last_seen * grown));
    // Beside an edge the new light is hard to tell from the other surface's, and the old would stay as an outline.
    let stirred = smoothstep(0.1, 0.5, frame.stirred);
    let jump = smoothstep(0.1, 1.0, abs(log2(grown)));
    let moved = length((before - in.uv) * frame.size);
    let moving = clamp(moved * 4.0, 0.0, 1.0);
    // Where a cloud's edge has come or gone since, the last frames show something else.
    let was = textureSampleLevel(history, linear_clamp, before, 0.0).a;
    let share = steam_share(in.uv);
    let changed = smoothstep(0.15, 0.6, abs(was - share));
    let cloud = max(share, was * 0.75);
    // Pull the old color toward the range its neighborhood shows now. Where nothing moves the range is wider and
    // the pull is slower: a wire or a bulb smaller than a pixel is missed by some frames, and would blink. Steam has
    // nothing so small.
    let offset = (old - mean) / max(spread * mix(STILL_RANGE, 1.6, moving), vec3f(2e-4 / SQUEEZE_FROM));
    let far = max(1.0, max(abs(offset.x), max(abs(offset.y), abs(offset.z))));
    let trust = STILL_TRUST * (1.0 - moving) * select(1.0 - smoothstep(0.0, 0.1, cloud), 1.0, in_front) * (1.0 - max(jump, stirred));
    let kept = mix(mean + (old - mean) / far, old, trust);
    let blend = mix(max(mix(0.07, 0.16, clamp(moved * 0.25, 0.0, 1.0)), max(0.8 * jump, STIRRED_BLEND * stirred)), 1.0, changed);
    return vec4f(max(release(from_ycocg(mix(kept, now, blend))), vec3f(0.0)), cloud);
}
