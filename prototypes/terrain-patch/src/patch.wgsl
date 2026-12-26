// Every pass of the throwaway terrain patch. Meters from the eye; light in lux and candela per square meter.

struct Frame {
    view_proj: mat4x4f,
    forward: vec4f, right: vec4f, up: vec4f,   // right and up are half the picture long
    sun: vec4f,                                // toward it
    eye: vec4f,                                // from the Earth's center in units of its radius; w is that radius
    wrapped: vec4f,                            // the eye's place on the ground, modulo WRAP
    cascades: array<mat4x4f, 4>,
}
struct Vertex { own: vec4f, parent: vec4f }    // w holds the place across the tile
struct Tile { u: vec4f, v: vec4f, up: vec4f, range: f32, texel: f32, wrapped: vec2f }

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<storage, read> tiles: array<Tile>;
@group(0) @binding(2) var<storage, read> vertices: array<Vertex>;
@group(0) @binding(3) var<storage, read> heights: array<f32>;
@group(0) @binding(4) var linear_clamp: sampler;
@group(0) @binding(5) var linear_repeat: sampler;
@group(0) @binding(6) var shadow_sampler: sampler_comparison;

@group(1) @binding(0) var colors: texture_2d_array<f32>;
@group(1) @binding(1) var slopes: texture_2d_array<f32>;
@group(1) @binding(2) var shadows: texture_depth_2d_array;
@group(1) @binding(3) var transmittance: texture_2d<f32>;
@group(1) @binding(4) var lit: texture_2d<f32>;
@group(1) @binding(5) var depth: texture_depth_2d;
@group(1) @binding(6) var bumps: texture_3d<f32>;
@group(1) @binding(7) var clouds: texture_2d<f32>;

const PI: f32 = 3.14159265;
const WRAP: f32 = 4096.0;
const HEIGHTS: u32 = 258u;
const TEXELS: f32 = 256.0;
const SUN: f32 = 120000.0;
const SKY: vec3f = vec3f(2600.0, 4000.0, 7600.0);

// ---- Noise on the ground, repeating every WRAP meters.

fn hash(c: vec2i, seed: u32) -> f32 {
    var h = u32(c.x) * 0x9E3779B1u ^ u32(c.y) * 0x85EBCA77u ^ seed * 0xC2B2AE3Du;
    h = (h ^ (h >> 15u)) * 0x2C1B3C6Du;
    h = (h ^ (h >> 12u)) * 0x297A2D39u;
    return f32((h ^ (h >> 15u)) >> 8u) / 16777216.0;
}

fn noise(place: vec2f, size: f32, seed: u32) -> f32 {
    let p = place / size;
    let cells = i32(WRAP / size);
    let c = vec2i(floor(p));
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    let a = ((c % cells) + cells) % cells;
    let b = (a + 1) % cells;
    return mix(mix(hash(a, seed), hash(vec2i(b.x, a.y), seed), s.x), mix(hash(vec2i(a.x, b.y), seed), hash(b, seed), s.x), s.y);
}

// ---- Tile synthesis: color and slope for every texel, from height and noise.

struct Whole { @builtin(position) position: vec4f, @location(0) uv: vec2f, @location(1) @interpolate(flat) tile: u32 }

@vertex
fn whole_vs(@builtin(vertex_index) i: u32, @builtin(instance_index) tile: u32) -> Whole {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return Whole(vec4f(uv * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0), uv, tile);
}

struct Synthesis { @location(0) color: vec4f, @location(1) slope: vec2f }

@fragment
fn synth_fs(in: Whole) -> Synthesis {
    let t = tiles[in.tile];
    let at = vec2u(in.position.xy) + 1u;
    let first = in.tile * HEIGHTS * HEIGHTS;
    let h = heights[first + at.y * HEIGHTS + at.x];
    let dx = heights[first + at.y * HEIGHTS + at.x + 1u] - heights[first + at.y * HEIGHTS + at.x - 1u];
    let dy = heights[first + (at.y + 1u) * HEIGHTS + at.x] - heights[first + (at.y - 1u) * HEIGHTS + at.x];
    let slope = vec2f(dx, dy) / (2.0 * t.texel);
    let place = t.wrapped + (in.uv - 0.5) * t.texel * TEXELS;
    var patchy = 0.0;
    var share = 0.5;
    for (var k = 0u; k < 6u; k++) {
        let size = 1024.0 / f32(1u << (2u * k));
        if size > 2.0 * t.texel { patchy += share * noise(place, size, k); } else { patchy += share * 0.5; }
        share *= 0.5;
    }
    let steep = smoothstep(0.35, 0.8, length(slope) + 0.4 * (patchy - 0.5));
    let grass = mix(vec3f(0.060, 0.085, 0.030), vec3f(0.140, 0.125, 0.060), patchy);
    let rock = mix(vec3f(0.150, 0.130, 0.115), vec3f(0.300, 0.275, 0.250), patchy);
    let color = mix(grass, rock, steep) * (0.9 + 0.2 * smoothstep(-2.0, 2.0, h / t.texel / 40.0));
    return Synthesis(vec4f(sqrt(color), mix(0.95, 0.7, steep)), slope * 0.25 + 0.5);
}

// ---- The tiles.

struct Ground {
    @builtin(position) position: vec4f,
    @location(0) place: vec3f,
    @location(1) uv: vec2f,
    @location(2) @interpolate(flat) tile: u32,
}

fn vertex(i: u32, tile: u32) -> Ground {
    let v = vertices[tile * 1225u + i];
    // Slides toward the parent's coarser shape over the outer 30% of the range.
    let slide = clamp((length(v.own.xyz) / tiles[tile].range - 0.7) / 0.3, 0.0, 1.0);
    return Ground(vec4f(0.0), mix(v.own.xyz, v.parent.xyz, slide), vec2f(v.own.w, v.parent.w), tile);
}

@vertex
fn ground_vs(@builtin(vertex_index) i: u32, @builtin(instance_index) tile: u32) -> Ground {
    var out = vertex(i, tile);
    out.position = frame.view_proj * vec4f(out.place, 1.0);
    return out;
}

// Instances count through the tiles once for each cascade; the cascade is in the upper bits.
@vertex
fn shadow_vs(@builtin(vertex_index) i: u32, @builtin(instance_index) instance: u32) -> @builtin(position) vec4f {
    return frame.cascades[instance >> 16u] * vec4f(vertex(i, instance & 0xFFFFu).place, 1.0);
}

fn sunlit(place: vec3f, taps: i32) -> f32 {
    for (var c = 0; c < 4; c++) {
        let q = frame.cascades[c] * vec4f(place, 1.0);
        if max(abs(q.x), abs(q.y)) > 0.97 || q.z <= 0.0 || q.z >= 1.0 { continue; }
        var sum = 0.0;
        for (var k = 0; k < taps; k++) {
            let o = (vec2f(f32(k % 4), f32(k / 4)) - 1.5 * f32(min(taps - 1, 1))) * 0.8 / 1024.0;
            sum += textureSampleCompareLevel(shadows, shadow_sampler, vec2f(q.x, -q.y) * 0.5 + 0.5 + o, c, q.z + 0.0004);
        }
        return sum / f32(taps);
    }
    return 1.0;
}

@fragment
fn ground_fs(in: Ground) -> @location(0) vec4f {
    let t = tiles[in.tile];
    let away = length(in.place);
    let a = textureSample(colors, linear_clamp, in.uv, in.tile);
    var slope = (textureSample(slopes, linear_clamp, in.uv, in.tile).xy - 0.5) * 4.0;
    // Up close, bumps finer than the texels.
    let place = frame.wrapped.xy + in.place.xz;
    var fine = 1.0;
    for (var k = 0u; k < 4u; k++) {
        let size = 0.5 / f32(1u << (2u * k));
        let seen = clamp(size / (away * 0.006) - 1.0, 0.0, 1.0);
        if seen <= 0.0 { continue; }
        let here = noise(place, size, 20u + k);
        slope += seen * 0.35 * (vec2f(noise(place + vec2f(size * 0.25, 0.0), size, 20u + k), noise(place + vec2f(0.0, size * 0.25), size, 20u + k)) - here);
        fine *= 1.0 + seen * 0.5 * (here - 0.5);
    }
    let n = normalize(t.up.xyz - slope.x * t.u.xyz - slope.y * t.v.xyz);
    let sun = frame.sun.xyz;
    let v = -in.place / away;
    let h = normalize(sun + v);
    let nl = max(dot(n, sun), 0.0);
    let nh = max(dot(n, h), 0.0);
    let alpha = a.w * a.w;
    let d = nh * nh * (alpha * alpha - 1.0) + 1.0;
    let shine = 0.04 * alpha * alpha / (PI * d * d) / (4.0 * max(max(dot(n, v), 0.05), nl));
    let above = normalize(frame.eye.xyz * frame.eye.w + in.place);
    let color = a.rgb * a.rgb * fine;
    let direct = SUN * through_air(1.0, dot(above, sun)) * nl * sunlit(in.place + n * away * 0.002, 16);
    return vec4f((color / PI + shine) * direct + color / PI * SKY * (0.5 + 0.5 * dot(n, above)), 1.0);
}

// ---- The air (Hillaire 2020): scattering at sea level per kilometer, height scales in kilometers.

const GROUND: f32 = 6371.0;
const TOP: f32 = 6471.0;
const RAYLEIGH: vec3f = vec3f(0.005802, 0.013558, 0.0331);
const MIE: f32 = 0.003996;
const OZONE: vec3f = vec3f(0.00065, 0.001881, 0.000085);

fn thinning(over: f32) -> vec3f { return vec3f(exp(-over / 8.0), exp(-over / 1.2), max(0.0, 1.0 - abs(over - 25.0) / 15.0)); }
fn dimming(m: vec3f) -> vec3f { return RAYLEIGH * m.x + vec3f(MIE * 1.11) * m.y + OZONE * m.z; }

// Distance along a ray from radius `r` with cosine `mu` to the sphere of radius `to`.
fn reach(r: f32, mu: f32, to: f32) -> f32 {
    let q = r * r * (mu * mu - 1.0) + to * to;
    return select(-r * mu + sqrt(max(q, 0.0)), -1.0, q < 0.0);
}

@fragment
fn transmittance_fs(in: Whole) -> @location(0) vec4f {
    let r = mix(GROUND, TOP, in.uv.y * in.uv.y);
    let mu = in.uv.x * 1.3 - 0.3;
    let far = reach(r, mu, TOP);
    var sum = vec3f(0.0);
    for (var i = 0; i < 40; i++) {
        let s = far * (f32(i) + 0.5) / 40.0;
        sum += dimming(thinning(max(sqrt(r * r + s * s + 2.0 * r * s * mu) - GROUND, 0.0)));
    }
    return vec4f(exp(-sum * far / 40.0), 1.0);
}

// `r` in Earth radii.
fn through_air(r: f32, mu: f32) -> vec3f {
    let over = clamp((r * GROUND - GROUND) / (TOP - GROUND), 0.0, 1.0);
    let light = textureSampleLevel(transmittance, linear_clamp, vec2f((mu + 0.3) / 1.3, sqrt(over)), 0.0).rgb;
    return light * smoothstep(-0.03, 0.0, mu + sqrt(max(2.0 * (r - 1.0), 0.0)));
}

fn ray(uv: vec2f) -> vec3f { return normalize(frame.forward.xyz + frame.right.xyz * (uv.x * 2.0 - 1.0) + frame.up.xyz * (1.0 - uv.y * 2.0)); }

// Meters to what this pixel shows, or a very long way.
fn distance_to(uv: vec2f, pixel: vec2i) -> f32 {
    let d = textureLoad(depth, pixel, 0);
    return select(0.1 / max(d, 1e-9) / dot(ray(uv), frame.forward.xyz), 1e9, d <= 0.0);
}

@fragment
fn air_fs(in: Whole) -> @location(0) vec4f {
    let pixel = vec2i(in.position.xy);
    let d = ray(in.uv);
    let solid = distance_to(in.uv, pixel);
    let r = length(frame.eye.xyz) * GROUND;
    let mu = dot(frame.eye.xyz, d) / length(frame.eye.xyz);
    var start = 0.0;
    var end = reach(r, mu, TOP);
    if r > TOP && end > 0.0 { start = max(0.0, -2.0 * r * mu - end); }
    let floor_ = reach(r, -mu, GROUND);
    if floor_ > 0.0 && mu < 0.0 { end = min(end, 2.0 * -r * mu - floor_); }
    end = min(end, solid / 1000.0);
    var light = vec3f(0.0);
    var through = vec3f(1.0);
    let c = dot(d, frame.sun.xyz);
    let rayleigh = 3.0 / (16.0 * PI) * (1.0 + c * c);
    let g = 0.8;
    let mie = 3.0 / (8.0 * PI) * (1.0 - g * g) * (1.0 + c * c) / ((2.0 + g * g) * pow(1.0 + g * g - 2.0 * g * c, 1.5));
    const STEPS: i32 = 32;
    for (var i = 0; i < STEPS && end > start; i++) {
        let a = f32(i) / f32(STEPS);
        let b = f32(i + 1) / f32(STEPS);
        let h = (end - start) * (b * b - a * a);
        let s = start + (end - start) * 0.5 * (a * a + b * b);
        let p = frame.eye.xyz * GROUND + d * s;
        let over = max(length(p) - GROUND, 0.0);
        let m = thinning(over);
        let k = dimming(m);
        let sun = SUN * through_air(1.0 + over / GROUND, dot(normalize(p), frame.sun.xyz)) * sunlit(d * s * 1000.0, 1);
        // Light scattered more than once is taken as even from all sides.
        let again = SUN * 0.03 * (RAYLEIGH / RAYLEIGH.z + 0.4) * smoothstep(-0.1, 0.2, dot(normalize(p), frame.sun.xyz));
        let source = sun * (RAYLEIGH * m.x * rayleigh + MIE * m.y * mie) + again * (RAYLEIGH * m.x + MIE * m.y) / (4.0 * PI) * 4.0;
        let pass_ = exp(-k * h);
        light += through * source * (1.0 - pass_) / max(k, vec3f(1e-9));
        through *= pass_;
    }
    if solid > 1e8 { return vec4f(light + through * select(0.0, 1.6e9, c > 0.99999), 1.0); }
    return vec4f(light + through * textureLoad(lit, pixel, 0).rgb, 1.0);
}

// ---- A layer of cloud, drawn at half size with fixed steps.

const BASE: f32 = 1.6;
const CEILING: f32 = 3.4;

fn cloud(p: vec3f, over: f32) -> f32 {
    let q = p * 0.14;
    let shape = textureSampleLevel(bumps, linear_repeat, q, 0.0).r * 0.6 + textureSampleLevel(bumps, linear_repeat, q * 2.7, 0.0).r * 0.27
        + textureSampleLevel(bumps, linear_repeat, q * 7.9, 0.0).r * 0.13;
    let rise = (over - BASE) / (CEILING - BASE);
    return 30.0 * clamp(shape - 0.52 - 0.25 * rise * rise, 0.0, 0.2) * smoothstep(0.0, 0.1, rise) * smoothstep(1.0, 0.8, rise);
}

@fragment
fn cloud_fs(in: Whole) -> @location(0) vec4f {
    let d = ray(in.uv);
    let solid = distance_to(in.uv, vec2i(in.position.xy) * 2);
    let r = length(frame.eye.xyz) * GROUND;
    let up = frame.eye.xyz / length(frame.eye.xyz);
    let mu = dot(up, d);
    if r > GROUND + CEILING && mu > -0.0001 { return vec4f(0.0, 0.0, 0.0, 1.0); }
    var span = vec2f(max(reach(r, mu, GROUND + BASE), 0.0), reach(r, mu, GROUND + CEILING));
    if r > GROUND + CEILING { span = vec2f(-2.0 * r * mu - span.y, -2.0 * r * mu - span.x); }
    span = vec2f(max(span.x, 0.0), min(min(span.y, solid / 1000.0), span.x + 40.0));
    if span.y <= span.x || span.x > 150.0 { return vec4f(0.0, 0.0, 0.0, 1.0); }
    let sun = frame.sun.xyz;
    let c = dot(d, sun);
    let phase = 0.7 * 0.0796 * 0.51 / pow(1.49 - 1.4 * c, 1.5) + 0.3 * 0.0796;
    var light = vec3f(0.0);
    var through = 1.0;
    const STEPS: i32 = 64;
    let h = (span.y - span.x) / f32(STEPS);
    let shift = vec3f(frame.wrapped.x, 0.0, frame.wrapped.y) / 1000.0;
    for (var i = 0; i < STEPS; i++) {
        let s = span.x + (f32(i) + hash(vec2i(in.position.xy), 9u)) * h;
        let p = d * s;
        let over = length(up * r + p) - GROUND;
        let k = cloud(p + shift, over);
        if k <= 0.0 { continue; }
        var above = 0.0;
        for (var j = 1; j <= 5; j++) {
            let q = p + sun * (f32(j) * 0.12);
            above += cloud(q + shift, length(up * r + q) - GROUND) * 0.12;
        }
        let pass_ = exp(-k * h);
        let lit_ = SUN * through_air(1.0 + over / GROUND, dot(up, sun)) * phase * (exp(-above) + 0.35 * exp(-0.25 * above)) + SKY * 0.12;
        light += through * (1.0 - pass_) * lit_;
        through *= pass_;
    }
    let fade = exp(-span.x / 60.0);
    return vec4f(light * fade, 1.0 - (1.0 - through) * fade);
}

// ---- Dust thrown up by an engine: ten thousand soft discs.

struct Speck { @builtin(position) position: vec4f, @location(0) uv: vec2f, @location(1) light: vec3f, @location(2) @interpolate(flat) cover: f32 }

@vertex
fn dust_vs(@builtin(vertex_index) i: u32, @builtin(instance_index) k: u32) -> Speck {
    let corner = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0 - 1.0;
    let dice = vec4f(hash(vec2i(i32(k), 1), 3u), hash(vec2i(i32(k), 2), 3u), hash(vec2i(i32(k), 3), 3u), hash(vec2i(i32(k), 4), 3u));
    let out = 60.0 * dice.x * dice.x + 2.0;
    var side = dice.yz * 2.0 - 1.0;
    side /= max(length(side), 0.01);
    let middle = tiles[0].u.w * normalize(vec3f(frame.forward.x, 0.0, frame.forward.z)) + vec3f(side.x * out, dice.w * dice.x * 14.0 - tiles[0].v.w, side.y * out);
    let size = 0.6 + 2.6 * dice.x;
    let place = middle + size * (normalize(frame.right.xyz) * corner.x + normalize(frame.up.xyz) * corner.y);
    let light = vec3f(0.30, 0.24, 0.18) / PI * (SUN * 0.4 * sunlit(middle, 1) * through_air(1.0, frame.sun.y) + SKY);
    return Speck(frame.view_proj * vec4f(place, 1.0), corner, light, 0.09 * (1.1 - dice.x));
}

@fragment
fn dust_fs(in: Speck) -> @location(0) vec4f {
    let soft = max(1.0 - dot(in.uv, in.uv), 0.0);
    return vec4f(in.light, 1.0) * (soft * soft * in.cover);
}

// ---- To the screen.

@fragment
fn finish_fs(in: Whole) -> @location(0) vec4f {
    let cover = textureSampleLevel(clouds, linear_clamp, in.uv, 0.0);
    let light = (textureLoad(lit, vec2i(in.position.xy), 0).rgb * cover.a + cover.rgb) * frame.sun.w;
    let c = clamp(light * (2.51 * light + 0.03) / (light * (2.43 * light + 0.59) + 0.14), vec3f(0.0), vec3f(1.0));
    return vec4f(select(1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055, 12.92 * c, c < vec3f(0.0031308)), 1.0);
}
