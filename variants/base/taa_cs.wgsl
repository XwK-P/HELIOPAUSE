// Averages each pixel with what it showed in the last frames, following the camera's motion and the steam's.
// Alpha remembers for a few frames how much of the pixel was steam.
//!include frame

@group(1) @binding(0) var lit: texture_2d<f32>;
@group(1) @binding(1) var history: texture_2d<f32>;
@group(1) @binding(2) var scene_depth: texture_depth_2d;
@group(1) @binding(3) var steam_moved: texture_2d<f32>;
@group(1) @binding(4) var result: texture_storage_2d<rgba16float, write>;

const SIDE: i32 = 8;
const WIDE: i32 = SIDE + 2 * APART;
const NARROW: i32 = SIDE + 2;
var<workgroup> looks: array<vec4f, 196>;
var<workgroup> depths: array<f32, 100>;
var<private> origin: vec2i;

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

// Whether a look along `dir` that ends `far` away passes through the free jet or right beside it.
fn passes_the_jet(dir: vec3f, far: f32) -> bool {
    let t = dot(frame.nozzle.xz - frame.camera.xz, dir.xz) / max(dot(dir.xz, dir.xz), 1e-6);
    let p = frame.camera + dir * t;
    let below = frame.nozzle.y - p.y;
    let within = below > 0.0 && p.y > frame.impact.y - 0.6 && distance(p.xz, frame.nozzle.xz) < 1.5 * frame.nozzle_radius + 0.145 * below;
    return frame.engine_level > 0.0 && t > 0.0 && t < far && within;
}

// What nine looks around a pixel find in the newest frame.
struct Around { sum: vec3f, squares: vec3f }

// The color, and how much of the light behind the steam gets through.
fn look(at: vec2i) -> vec4f { let q = at - origin + APART; return looks[q.y * WIDE + q.x]; }
fn look_up(at: vec2i) -> vec4f {
    let c = textureLoad(lit, at, 0);
    return vec4f(to_ycocg(squeeze(c.rgb)), c.a);
}

fn add(around: ptr<function, Around>, c: vec3f) {
    (*around).sum += c;
    (*around).squares += c * c;
}

const STILL_RANGE: f32 = 3.0;     // standard deviations
const STILL_TRUST: f32 = 0.75;
// Pixels from one look around a pixel of the cloud to the next. With the pixels per ray, 2 or 4, each pixel of a ray's
// block would find another answer, and the blocks would show. Tuned by judgment.
const APART: i32 = 3;
const FIRE: f32 = 0.15;           // no steam is as bright as this, and all of the jet but its rim is. Tuned by judgment
const RIM_BLEND: f32 = 0.7;       // share of the newest frame at the fire's edge. Tuned by judgment
const CLEARANCE: f32 = 2.0;       // m; what the cloud's surface comes nearer to may be hidden any moment. Tuned by judgment
const STIRRED_BLEND: f32 = 0.6;   // share of the newest frame while the light jumps

const NEXT = vec3f(-1.0, 0.0, 1.0);

@compute @workgroup_size(8, 8)
fn taa_cs(@builtin(global_invocation_id) id: vec3u, @builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) index: u32) {
    origin = vec2i(group.xy) * SIDE;
    let last = vec2i(frame.size) - 1;
    for (var k = i32(index); k < WIDE * WIDE; k += 64) {
        looks[k] = look_up(clamp(origin - APART + vec2i(k % WIDE, k / WIDE), vec2i(0), last));
    }
    for (var k = i32(index); k < NARROW * NARROW; k += 64) {
        depths[k] = textureLoad(scene_depth, clamp(origin - 1 + vec2i(k % NARROW, k / NARROW), vec2i(0), last), 0);
    }
    workgroupBarrier();
    if any(id.xy >= vec2u(frame.size)) { return; }
    textureStore(result, id.xy, average(vec2i(id.xy), (vec2f(id.xy) + 0.5) / frame.size));
}

fn average(pixel: vec2i, uv: vec2f) -> vec4f {
    let last = vec2i(frame.size) - 1;
    // Undoes this frame's sub-pixel shift, so that a still picture stays put.
    let shift = vec2f(frame.jitter.x, -frame.jitter.y) * 0.5 * frame.size;
    let across = exp(-2.2 * (NEXT - shift.x) * (NEXT - shift.x));
    let down = exp(-2.2 * (NEXT - shift.y) * (NEXT - shift.y));
    var around = Around();
    var closest = 0.0;
    var brightest = 0.0;
    var darkest = 1.0;
    var now = vec3f(0.0);
    var hidden = 0.0;
    for (var k = 0; k < 9; k++) {
        let q = pixel + vec2i(k % 3, k / 3) - 1;
        let seen = look(q);
        let c = seen.rgb;
        add(&around, c);
        let w = across[k % 3] * down[k / 3];
        now += c * w;
        hidden += seen.a * w;
        brightest = max(brightest, c.x);
        darkest = min(darkest, c.x);
        closest = max(closest, depths[(q.y - origin.y + 1) * NARROW + q.x - origin.x + 1]);
    }
    let weight = 1.0 / (dot(across, vec3f(1.0)) * dot(down, vec3f(1.0)));
    now *= weight;
    hidden = 1.0 - hidden * weight;
    var before = previous_uv(uv, closest);
    let steam = steam_nearby(uv);
    // A wire in front of the cloud stays where it is while the cloud drifts by behind it, and so does the fire's edge.
    var solid = 1e9;
    if closest > 0.0 { solid = distance(world_from_depth(uv, closest), frame.camera); }
    let clearance = steam.w / max(steam.z, 1e-3) - solid;
    let in_front = clearance > 0.0;
    // The fire's own edge moves by pixels from picture to picture, is smooth by itself, and nobody knows where it was.
    let rim = select(0.0, smoothstep(0.05, 0.4, 1.0 - darkest / brightest), brightest > 0.3 * FIRE && passes_the_jet(view_ray(uv), solid));
    let cloudy = steam.z > 0.5 && !in_front && brightest < FIRE && rim < 1.0;
    if cloudy { before = uv + steam.xy / steam.z; }
    // Where one ray through the steam covers several pixels, those beside a pixel show no more than it does itself. What
    // the cloud looks like around there takes a wider look, or each picture's few rays would stand alone as grain.
    let coarse = cloudy && f32(textureDimensions(steam_moved).x) < 0.75 * frame.size.x;
    var looks = 9.0;
    var cloud_there = now;
    if coarse {
        var sum = now;
        var count = 1.0;
        for (var k = 0; k < 9; k++) {
            let seen = look(pixel + (vec2i(k % 3, k / 3) - 1) * APART);
            let c = seen.rgb;
            // Neither the fire nor what stands before the cloud belongs to it.
            if c.x > FIRE || 1.0 - seen.a < 0.7 * hidden { continue; }
            add(&around, c);
            sum += c;
            count += 1.0;
        }
        looks += count - 1.0;
        cloud_there = sum / count;
    }
    let mean = around.sum / looks;
    let spread = sqrt(max(around.squares / looks - mean * mean, vec3f(0.0)));
    let known = frame.prev_exposure > 0.0 && all(before > vec2f(0.0)) && all(before < vec2f(1.0));
    if !known { return vec4f(release(from_ycocg(now)), hidden); }
    // Where the light jumps with the fire's, the last pictures are brought nearer to the new light and count for less,
    // or a dark ring of the old one would stay around everything that stands before the sky.
    let last_seen = history_at(before) * (frame.exposure / frame.prev_exposure);
    let most = clamp(frame.kindled, 0.5, 2.0);
    let grown = clamp(luminance(release(from_ycocg(mean))) / max(luminance(last_seen), 1e-9), min(most, 1.0), max(most, 1.0));
    let old = to_ycocg(squeeze(last_seen * grown));
    // Beside an edge the new light is hard to tell from the other surface's, and the old would stay as an outline.
    let stirred = smoothstep(0.1, 0.5, frame.stirred);
    let jump = smoothstep(0.1, 1.0, abs(log2(grown)));
    let moved = length((before - uv) * frame.size);
    let moving = clamp(moved * 4.0, 0.0, 1.0);
    // Where a cloud's edge has come or gone since, the last frames show something else. So do they where the cloud was
    // hidden behind a post: a fast cloud would drag the post's old color along with it.
    let covered = textureGather(3, history, linear_clamp, before);
    let was = dot(covered, vec4f(0.25));
    let bared = hidden - min(min(covered.x, covered.y), min(covered.z, covered.w));
    let changed = select(smoothstep(0.15, 0.6, abs(was - hidden)), smoothstep(0.05, 0.3, bared), cloudy);
    let cloud = mix(mix(was, hidden, 0.4), hidden, changed);
    // Pull the old color toward the range its neighborhood shows now. Where nothing moves the range is wider and
    // the pull is slower: a wire or a bulb smaller than a pixel is missed by some frames, and would blink. Steam has
    // nothing so small.
    let offset = (old - mean) / max(spread * mix(STILL_RANGE, 1.6, moving), vec3f(2e-4 / SQUEEZE_FROM));
    let far = max(1.0, max(abs(offset.x), max(abs(offset.y), abs(offset.z))));
    let trust = STILL_TRUST * (1.0 - moving) * select(1.0 - smoothstep(0.0, 0.1, cloud), smoothstep(0.0, CLEARANCE, clearance), in_front) * (1.0 - max(jump, stirred));
    let kept = mix(mean + (old - mean) / far, old, trust);
    // Steam that comes out from behind the fire has left the fire's light there.
    let lost = max(changed, select(0.0, smoothstep(1.3, 2.0, old.x / max(cloud_there.x, 1e-6)), cloudy && old.x > 0.3 * FIRE));
    // There a pixel of the new frame alone is one of the few rays, and what lies around it tells more.
    now = mix(now, cloud_there, lost);
    let blend = mix(max(mix(0.07, 0.16, clamp(moved * 0.25, 0.0, 1.0)), max(0.8 * jump, max(STIRRED_BLEND * stirred, RIM_BLEND * rim))), 1.0, lost);
    return vec4f(max(release(from_ycocg(mix(kept, now, blend))), vec3f(0.0)), cloud);
}
