// What the eye makes of light, and what the screen shows of that.
//!include frame

// Mirrors the constant of the same name in src/lib.rs.
const HEADROOM: f32 = 8.0;

// Share of light the eye scatters into the veil (docs/direction, night engine firing, 4.8).
const VEIL: f32 = 0.10;

// Weights of the gray that bright color fades toward.
const PALE: vec3f = vec3f(0.25, 0.40, 0.35);

// Our film: an S-shaped curve on the logarithm of light, after a fifth of the color is taken out and before it
// is put back. So a hot source goes white in the middle and keeps its color at the edge. Its shape and its 1.4 of
// color come from AgX, a look by Troy Sobotka, in the short form that Benjamin Wrensch gave it
// (LICENSES/MIT-minimal-agx.txt). The rest is tuned by judgment.
fn film(color: vec3f) -> vec3f {
    let x = pow(max(mix(color, vec3f(dot(color, PALE)), 0.2), vec3f(0.0)), vec3f(0.757));
    var c = clamp(1.067 * pow(x / (x + 0.404), vec3f(1.155)) - 0.0128, vec3f(0.0), vec3f(1.0));
    c = mix(vec3f(luminance(c)), c, 1.4);
    c = mix(vec3f(dot(c, PALE)), c, 1.25);
    return pow(max(c, vec3f(0.0)), vec3f(2.2));
}

// Eyes and film used to lamplight take it for nearly white: 3,400 K drawn as the screen's white (Bradford).
const LAMPLIGHT = mat3x3f(0.8228, 0.0150, 0.0299, -0.3184, 1.1099, 0.1095, -0.0635, -0.0245, 2.2609);

// In very dim light the eye sees no color and is more sensitive to blue. `real` is the brightness before the eye
// adapted, cd/m². Film keeps its color.
fn night_vision(c: vec3f, real: f32) -> vec3f {
    let day = select(1.0, smoothstep(-3.5, -1.0, log2(max(real, 1e-7)) / 3.3219), frame.local_eye > 0.0);
    let rod = dot(c, vec3f(0.08, 0.60, 0.42));
    return mix(rod * vec3f(0.82, 1.0, 1.06), max(LAMPLIGHT * c, vec3f(0.0)), day);
}

// Each part of the retina adapts to the light that falls near it, so the eye reads a flame and the steel beside
// it at once, where a camera must choose. `around` is the light of the wider neighborhood: with that alone,
// what is brighter than its neighbor stays so, and the bright spots of the jet keep their contrast.
fn locally_adapted(c: vec3f, around: vec3f) -> vec3f {
    if frame.local_eye <= 0.0 { return c; }
    let stops = log2(luminance(around) / 0.18 + 1e-4);
    // It closes against glare far more than it opens for the dark.
    return c * exp2(-frame.local_eye * select(0.25 * stops, stops, stops > 0.0));
}

// Light on the screen, 1 for its white, for light that reaches the eye with `around` in its wider neighborhood.
// `closing` is how much less of it the eye will let in later.
fn on_screen(light: vec3f, around: vec3f, closing: f32) -> vec3f {
    let seen = mix(light, around, VEIL) * closing;
    let real = luminance(seen) / (HEADROOM * frame.exposure * closing);
    // While the whole eye is still closing, its parts adapt to what will be left to them. Else a lamp that the fire
    // is about to outshine would stand in a dark ring for a moment.
    return film(night_vision(locally_adapted(seen, around * min(closing, frame.parts_ahead)), real));
}
