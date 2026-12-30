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

// The place that the picture shows at `uv`, as a homogeneous point. What was drawn this time is shifted by the jitter.
fn seen_at(uv: vec2f, depth: f32) -> vec4f {
    return frame.inv_view_proj * vec4f(vec2f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0) + frame.jitter, max(depth, 1e-7), 1.0);
}

// Where the last frame showed that place.
fn previous_uv(there: vec4f) -> vec2f {
    let q = frame.prev_view_proj * vec4f(there.xyz / there.w, 1.0);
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

struct Steam { moved: vec4f, share: f32 }

// How the steam at `uv` or beside it has moved, how much of it there is, and how far away. What stands behind a
// cloud's edge goes along with it, or the edge would be averaged with places it has never been.
// And how much of the picture around `uv` is steam. Its rays pass another corner of their block every time, so at the
// cloud's edge a single one says yes and no by turns, and the edge would never be averaged.
fn steam_nearby(uv: vec2f) -> Steam {
    let step = 1.0 / vec2f(textureDimensions(steam_moved));
    let at = uv - frame.ray_corner * step;
    var most = textureSampleLevel(steam_moved, linear_clamp, at, 0.0);
    var sum = 0.0;
    for (var k = 0; k < 4; k++) {
        let o = vec2f(f32(k & 1), f32(k >> 1)) * 2.0 - 1.0;
        let beside = textureSampleLevel(steam_moved, linear_clamp, at + o * step, 0.0);
        if beside.z > most.z { most = beside; }
        sum += beside.z;
    }
    return Steam(most, 0.25 * sum);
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
fn look(at: vec2i) -> vec4f {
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
const FIRE: f32 = 0.15;           // all of the jet but its rim is brighter than this, and the steam beside it isn't. Tuned by judgment
const LAMP: f32 = 3.0;            // so is a lamp, and so many times brighter than all beside the pixel. Tuned to a floodlight that the cloud passes
const CLEARANCE: f32 = 2.0;       // m; what the cloud's surface comes nearer to may be hidden any moment. Tuned by judgment
const STIRRED_BLEND: f32 = 0.6;   // share of the newest frame while the light jumps

const NEXT = vec3f(-1.0, 0.0, 1.0);

// What the newest frame shows at a pixel, how much of it steam hides, and the nearest surface, the brightest and the
// darkest color around it.
struct Newest { color: vec3f, hidden: f32, closest: f32, brightest: f32, darkest: f32 }

fn newest(around: ptr<function, Around>, pixel: vec2i, last: vec2i) -> Newest {
    // Undoes this frame's sub-pixel shift, so that a still picture stays put.
    let shift = vec2f(frame.jitter.x, -frame.jitter.y) * 0.5 * frame.size;
    let across = exp(-2.2 * (NEXT - shift.x) * (NEXT - shift.x));
    let down = exp(-2.2 * (NEXT - shift.y) * (NEXT - shift.y));
    var out = Newest(vec3f(0.0), 0.0, 0.0, 0.0, 1.0);
    for (var k = 0; k < 9; k++) {
        let q = clamp(pixel + vec2i(k % 3, k / 3) - 1, vec2i(0), last);
        let seen = look(q);
        let c = seen.rgb;
        add(around, c);
        let w = across[k % 3] * down[k / 3];
        out.color += c * w;
        out.hidden += seen.a * w;
        out.brightest = max(out.brightest, c.x);
        out.darkest = min(out.darkest, c.x);
        out.closest = max(out.closest, textureLoad(scene_depth, q, 0));
    }
    let weight = 1.0 / (dot(across, vec3f(1.0)) * dot(down, vec3f(1.0)));
    out.color *= weight;
    out.hidden = 1.0 - out.hidden * weight;
    return out;
}

// Where one ray through the steam covers several pixels, those beside a pixel show no more than it does itself. What the
// cloud looks like around there takes a wider look, or each picture's few rays would stand alone as grain. Gives back
// the mean color of the cloud, and how many looks it took.
fn cloud_around(around: ptr<function, Around>, pixel: vec2i, last: vec2i, now: Newest, by_the_jet: bool) -> vec4f {
    var sum = vec4f(now.color, 1.0);
    for (var k = 0; k < 9; k++) {
        let seen = look(clamp(pixel + (vec2i(k % 3, k / 3) - 1) * APART, vec2i(0), last));
        let c = seen.rgb;
        // Neither the fire nor a lamp nor what stands before the cloud belongs to it.
        let shines = c.x > FIRE && (by_the_jet || c.x > LAMP * now.brightest);
        if shines || 1.0 - seen.a < 0.7 * now.hidden { continue; }
        add(around, c);
        sum += vec4f(c, 1.0);
    }
    return vec4f(sum.rgb / sum.w, sum.w);
}

// How far a cloud's edge has come or gone since the last frames, which then show something else, and what the next ones
// shall remember as the share of steam. `before` is where the pixel's content was, and `share` how much of the picture
// around it is steam.
struct Edge { changed: f32, cloud: f32 }

fn cloud_edge(before: vec2f, share: f32, now: Newest, cloudy: bool) -> Edge {
    let covered = textureGather(3, history, linear_clamp, before);
    let was = dot(covered, vec4f(0.25));
    var solid = now.closest > 0.0;
    if cloudy && !solid { solid = any(textureGather(scene_depth, nearest_clamp, before) > vec4f(0.0)); }
    if !solid { return Edge(smoothstep(0.15, 0.6, abs(was - share)), max(share, was * 0.75)); }
    // A fast cloud would drag the color of a post along with it, so there it has to be told pixel by pixel.
    let bared = now.hidden - min(min(covered.x, covered.y), min(covered.z, covered.w));
    let changed = select(smoothstep(0.15, 0.6, abs(was - now.hidden)), smoothstep(0.05, 0.3, bared), cloudy);
    return Edge(changed, mix(mix(was, now.hidden, 0.4), now.hidden, changed));
}

@fragment
fn taa_fs(in: Fullscreen) -> @location(0) vec4f {
    let pixel = vec2i(in.position.xy);
    let last = vec2i(frame.size) - 1;
    var around = Around();
    let now = newest(&around, pixel, last);
    let there = seen_at(in.uv, now.closest);
    var before = previous_uv(there);
    let nearby = steam_nearby(in.uv);
    let steam = nearby.moved;
    // A wire in front of the cloud stays where it is while the cloud drifts by behind it, and so does the fire's edge.
    var solid = 1e9;
    if now.closest > 0.0 { solid = distance(there.xyz / there.w, frame.camera); }
    let clearance = steam.w / max(steam.z, 1e-3) - solid;
    let in_front = clearance > 0.0;
    // The jet doesn't drift with the steam before it or behind it. The steam at its foot can be as bright as the jet's
    // rim, and so can steel that it lights, so only what lies in line with the jet can be fire.
    let by_the_jet = now.brightest > 0.3 * FIRE && passes_the_jet(view_ray(in.uv), solid);
    let fire = by_the_jet && (now.brightest > FIRE || now.darkest < 0.6 * now.brightest);
    let cloudy = steam.z > select(0.5, 0.1, now.closest <= 0.0) && !in_front && !fire;
    if cloudy { before = in.uv + steam.xy / steam.z; }
    let coarse = cloudy && f32(textureDimensions(steam_moved).x) < 0.75 * frame.size.x;
    var cloud = vec4f(now.color, 1.0);
    if coarse { cloud = cloud_around(&around, pixel, last, now, by_the_jet); }
    let looks = 8.0 + cloud.w;
    let mean = around.sum / looks;
    let spread = sqrt(max(around.squares / looks - mean * mean, vec3f(0.0)));
    let known = frame.prev_exposure > 0.0 && all(before > vec2f(0.0)) && all(before < vec2f(1.0));
    if !known { return vec4f(release(from_ycocg(now.color)), nearby.share); }
    // Where the light jumps with the fire's, the last pictures are brought nearer to the new light and count for less,
    // or a dark ring of the old one would stay around everything that stands before the sky.
    let last_seen = history_at(before) * (frame.exposure / frame.prev_exposure);
    let most = clamp(frame.kindled, 0.5, 2.0);
    let grown = clamp(luminance(release(from_ycocg(mean))) / max(luminance(last_seen), 1e-9), min(most, 1.0), max(most, 1.0));
    let old = to_ycocg(squeeze(last_seen * grown));
    // Beside an edge the new light is hard to tell from the other surface's, and the old would stay as an outline.
    let stirred = smoothstep(0.1, 0.5, frame.stirred);
    let jump = smoothstep(0.1, 1.0, abs(log2(grown)));
    let moved = length((before - in.uv) * frame.size);
    let moving = clamp(moved * 4.0, 0.0, 1.0);
    let edge = cloud_edge(before, nearby.share, now, cloudy);
    // Pull the old color toward the range its neighborhood shows now. Where nothing moves the range is wider and
    // the pull is slower: a wire or a bulb smaller than a pixel is missed by some frames, and would blink. Steam has
    // nothing so small.
    let offset = (old - mean) / max(spread * mix(STILL_RANGE, 1.6, moving), vec3f(2e-4 / SQUEEZE_FROM));
    let far = max(1.0, max(abs(offset.x), max(abs(offset.y), abs(offset.z))));
    let trust = STILL_TRUST * (1.0 - moving) * select(1.0 - smoothstep(0.0, 0.1, edge.cloud), smoothstep(0.0, CLEARANCE, clearance), in_front) * (1.0 - max(jump, stirred));
    let kept = mix(mean + (old - mean) / far, old, trust);
    // Steam that comes out from behind the fire has left the fire's light there.
    let lost = max(edge.changed, select(0.0, smoothstep(1.3, 2.0, old.x / max(cloud.x, 1e-6)), cloudy && by_the_jet && old.x > 0.3 * FIRE));
    // There a pixel of the new frame alone is one of the few rays, and what lies around it tells more.
    let shown = mix(now.color, cloud.rgb, lost);
    let blend = mix(max(mix(0.07, 0.16, clamp(moved * 0.25, 0.0, 1.0)), max(0.8 * jump, STIRRED_BLEND * stirred)), 1.0, lost);
    return vec4f(max(release(from_ycocg(mix(kept, shown, blend))), vec3f(0.0)), edge.cloud);
}
