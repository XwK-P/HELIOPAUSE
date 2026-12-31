//! Draws HELIOPAUSE's outside view (docs/tech/03).
//!
//! The renderer reads what the simulation shows (`helio-seen`) and never writes back.
//! It needs a wgpu device and a texture to draw into, and nothing of the engine around it, so the
//! same code runs inside the game's window, in a browser, and on a machine without a screen.

mod blue_noise;
pub mod frame;
pub mod gpu;
pub mod passes;
pub mod profile;
pub mod scene;
mod shaders;
pub mod stage;
mod trace;
mod view;

use glam::{Mat4, Vec2, Vec3, Vec4};
use helio_packets::Plume;
use helio_render_plume::glow::black_body;
use helio_seen::{EngineFx, Seen};
use helio_shape::{EngineShape, Mesh, StandLayout};
use wgpu::*;

pub use frame::Camera;
use frame::{FrameUniform, halton, inverse, projection, ray_corner};
use gpu::{Bind, Gpu};
use passes::meter::Adaptation;
use passes::plume::FIRE_DIAL;
use passes::steam::SteamQuality;
use profile::Profiler;
use scene::{Scene, v3};
pub use view::Inside;
use view::{Passes, View};

/// Light the clear desert air scatters out of a beam, 1/m. One can see 20 km (PRP-M22).
const HAZE: f32 = 3.9 / 20_000.0;

/// Images store light this many times darker than the screen shows it. A lamp's bulb is a million times
/// brighter than the wall it lights, more than a half-size float can hold otherwise.
const HEADROOM: f32 = 8.0;

/// Share of a difference in brightness, in stops, that the eye evens out between parts of the view.
const LOCAL_EYE: f32 = 0.6;

/// How long pictures from before a sudden change of light stay out of the average, s, and how much of that each picture
/// takes at least, so that a paused game settles too.
const STIRRED_FOR: f32 = 0.12;
const LEAST_REST: f32 = 1.0 / 60.0;

/// For this long after a fire starts, and again after the jet does, every view ray through the steam is followed, s. The
/// cloud and its light are too new for the pictures before to fill in for the rest.
const ALL_RAYS: f32 = 1.0;

/// The reflection on wet ground and the light inside the steam are worked out anew once they are older than this, s: in
/// every picture at 60 a second, and in fewer of them the faster they come. Tuned by judgment.
const STAYS_FRESH: f32 = 1.0 / 70.0;

/// Alcohol burning in the open that makes the leftover flame as large as it gets, kg/s.
const LAZY_FLOW: f64 = 0.3;
/// How long that flame takes to grow when more fuel comes, and to burn up what still hangs in the air once less does,
/// s. Tuned by judgment.
const LAZY_GROWS: f32 = 0.12;
const LAZY_DIES: f32 = 0.35;
/// What is left of it goes out here.
const LAZY_ENDS: f32 = 1e-3;

/// Settings that trade picture quality for speed. They never change what happens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quality {
    pub shadow_resolution: u32,
    pub steam: SteamQuality,
}

impl Quality {
    pub const MINIMUM: Quality = Quality { shadow_resolution: 512, steam: SteamQuality::MINIMUM };
    pub const RECOMMENDED: Quality = Quality { shadow_resolution: 1024, steam: SteamQuality::RECOMMENDED };
    pub const HIGH: Quality = Quality { shadow_resolution: 1024, steam: SteamQuality::HIGH };
    /// High with a finer cloud, for the fastest graphics cards.
    pub const ULTRA: Quality = Quality { shadow_resolution: 1024, steam: SteamQuality::ULTRA };
    /// For checks on a machine without a graphics card.
    pub const CHECK: Quality = Quality { shadow_resolution: 256, steam: SteamQuality::CHECK };
}

/// The choices for players, by name.
pub const QUALITIES: [(&str, Quality); 4] =
    [("Minimum", Quality::MINIMUM), ("Recommended", Quality::RECOMMENDED), ("High", Quality::HIGH), ("Ultra", Quality::ULTRA)];

/// What stands on the site and never changes. It may be another stand than the night firing's, with another engine and at another
/// outside pressure: the exhaust gets the room between `nozzle_exit` and `impact`, and is that of `rated`.
#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub layout: StandLayout,
    pub engine: EngineShape,
    /// The engine's exhaust at rated chamber pressure, in the air that stands here.
    pub rated: Plume,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Exposure {
    /// Adapts as an eye does, then shifts by this many stops.
    Eye(f32),
    /// An eye that has had all the time it needs, for single pictures.
    Settled(f32),
    /// Set by hand like a photograph: display white over candela per square meter.
    Fixed(f32),
}

/// Makes the exhaust's light swing by `share` of itself, `hertz` times a second, for a check.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flicker {
    pub share: f64,
    pub hertz: f64,
}

impl Flicker {
    /// The light over its steady value, on average over the `dt` seconds before `time`.
    fn mean(self, time: f64, dt: f64) -> f64 {
        let turn = std::f64::consts::TAU * self.hertz;
        let half = 0.5 * turn * dt;
        let washed_out = if half > 1e-6 { half.sin() / half } else { 1.0 };
        1.0 + self.share * (turn * time - half).sin() * washed_out
    }
}

pub struct Renderer {
    pub exposure: Exposure,
    /// The night sky's light: 1, or 0 for a check in the dark.
    pub night: f32,
    /// The light of every flame and spark: 1, or 0 for a check with the exhaust dark. Its smoke still hides what is behind it, and
    /// hot metal still glows. Set it before the first picture, because light from before lingers in the steam and in the average.
    pub fire: f32,
    /// Lets brightness on the screen rise only slowly (game design, 8.7).
    pub reduced_flash: bool,
    /// How far each part of the eye adapts to the light near it: 0 not at all, 1 all the way to middle gray.
    pub local_eye: f32,
    /// Forced on the exhaust's light by a check.
    pub flicker: Option<Flicker>,
    gpu: Gpu,
    scene: Scene,
    frame: FrameUniform,
    frame_buffer: Buffer,
    frame_group: BindGroup,
    mirror_buffer: Buffer,
    mirror_group: BindGroup,
    passes: Passes,
    view: View,
    eye: Adaptation,
    /// The next picture has none before it to go by.
    fresh: bool,
    camera: Option<Camera>,
    /// `jet_strength` at the end of the last picture's time.
    level_before: Option<f32>,
    /// The engine has been at power since its chamber was last empty.
    burned: bool,
    /// The leftover flame in the last picture, over the most there is.
    leftover_before: Option<f32>,
    /// Whether any flame burns, and whether the jet does. And the time since one of these began, s.
    burning: ([bool; 2], f32),
    /// What the reflection on wet ground was last drawn for, and what the light inside the steam was last worked out for.
    reflection: Kept,
    steam_light: Kept,
}

impl Renderer {
    /// Creates every pipeline and everything that depends only on the scene.
    /// `size` is the size drawn at; the target may be larger or smaller.
    pub fn new(gpu: Gpu, size: [u32; 2], output_format: TextureFormat, site: Site, quality: Quality) -> Renderer {
        Renderer::build(gpu, size, output_format, site, quality, None)
    }

    /// As `new`, with more solid parts standing in the scene, for a check. They are drawn, lit and throw shadows like
    /// the stand. Steam passes through them, and no light bounces off them.
    pub fn with_props(gpu: Gpu, size: [u32; 2], output_format: TextureFormat, site: Site, quality: Quality, props: &Mesh) -> Renderer {
        Renderer::build(gpu, size, output_format, site, quality, Some(props))
    }

    fn build(gpu: Gpu, size: [u32; 2], output_format: TextureFormat, site: Site, quality: Quality, props: Option<&Mesh>) -> Renderer {
        let scene = Scene::new(&gpu, site.layout, site.engine, props);
        let frame = FrameUniform::default();
        let frame_buffer = gpu.uniform("frame", &frame);
        let mirror_buffer = gpu.uniform("mirrored frame", &frame);
        let shared = Shared::new(&gpu);
        let (frame_layout, frame_group) = shared.bind(&gpu, &frame_buffer);
        let (_, mirror_group) = shared.bind(&gpu, &mirror_buffer);
        let passes = Passes::new(&gpu, &frame_layout, &scene, &site, quality, output_format);
        let view = View::new(&gpu, &passes, size);
        Renderer {
            exposure: Exposure::Eye(0.0),
            night: 1.0,
            fire: 1.0,
            reduced_flash: false,
            local_eye: LOCAL_EYE,
            flicker: None,
            level_before: None,
            burned: false,
            leftover_before: None,
            burning: ([false; 2], ALL_RAYS),
            reflection: Kept::default(),
            steam_light: Kept::default(),
            fresh: true,
            camera: None,
            gpu,
            scene,
            frame,
            frame_buffer,
            frame_group,
            mirror_buffer,
            mirror_group,
            passes,
            view,
            eye: Adaptation::default(),
        }
    }

    /// Times each group of passes on the graphics card, or stops doing so.
    pub fn profile(&mut self, on: bool) {
        if on != self.passes.profiler.is_some() {
            self.passes.profiler = if on { Profiler::new(&self.gpu) } else { None };
        }
    }

    /// There while profiling, if this graphics card can.
    pub fn profiler(&mut self) -> Option<&mut Profiler> {
        self.passes.profiler.as_mut()
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        if size != self.view.size {
            self.view = View::new(&self.gpu, &self.passes, size);
            self.fresh = true;
        }
    }

    /// Moves everything that drifts (steam, exposure) forward by `dt` seconds to the moment `seen` shows.
    /// The commands recorded by the last `draw` must have been submitted.
    pub fn advance(&mut self, seen: &Seen, dt: f32) {
        self.passes.meter.collect();
        let mut clock = self.passes.profiler.as_mut();
        if let Some(clock) = &mut clock {
            clock.begin();
        }
        self.passes.steam.advance(&self.gpu, seen, dt, clock);
        if let Some(clock) = &mut self.passes.profiler {
            clock.hand_over("steam air");
        }
        let f = &mut self.frame;
        f.time = seen.time.seconds() as f32;
        f.dt = dt;
        let engine = seen.engines.first().copied().unwrap_or_default();
        // A picture shows the mean of the time it stands for. Light that swings faster would beat against the
        // pictures if it were read at one moment (direction sheet, 4.4).
        let level = jet_strength(&engine) as f32;
        f.engine_level = 0.5 * (level + self.level_before.replace(level).unwrap_or(level));
        f.fire_dial = FIRE_DIAL * self.fire * self.flicker.map_or(1.0, |flicker| flicker.mean(seen.time.seconds(), f64::from(dt))) as f32;
        f.igniter = engine.igniter as f32 * self.fire;
        // The flame of a dying jet falls back to the lip, where what is left in the engine then burns on.
        self.burned = level > 0.2 || self.burned && level > 0.0;
        let dying = if self.burned { 1.0 - smoothstep(0.012, 0.035, f.engine_level) } else { 0.0 };
        let fed = dying.max((engine.lazy_flow / LAZY_FLOW).min(1.0) as f32);
        // A flame needs a moment to fill the space that more fuel gives it, and to leave it again.
        f.lazy = self.leftover_before.map_or(fed, |last| {
            let pace = if fed > last { LAZY_GROWS } else { LAZY_DIES };
            last + (fed - last) * (1.0 - (-dt / pace).exp())
        });
        if fed <= 0.0 && f.lazy < LAZY_ENDS {
            f.lazy = 0.0;
        }
        self.leftover_before = Some(f.lazy);
        f.lip_glow = glow_of_metal(engine.wall_temperature[1]);
        f.wind = Vec3::new(seen.air.wind[0] as f32, 0.0, seen.air.wind[1] as f32);
        self.light_up(seen, dt);
        self.expose(dt);
        let f = &self.frame;
        self.passes.bounce.update(&self.gpu, &f.emitters, &f.lamps, &self.scene, f.exposure);
    }

    fn light_up(&mut self, seen: &Seen, dt: f32) {
        let layout = &self.scene.layout;
        let f = &mut self.frame;
        f.nozzle = v3(layout.nozzle_exit);
        f.nozzle_radius = self.scene.engine.exit_radius as f32;
        f.impact = v3(layout.impact);
        f.bucket_exit = v3(layout.bucket_exit);
        f.emitter_count = if f.engine_level + f.lazy + f.igniter > 0.0 { f.emitters.len() as u32 } else { 0 };
        let burning = [f.igniter + f.lazy + f.engine_level, f.engine_level].map(|flame| flame > 0.0);
        let started = burning.iter().zip(self.burning.0).any(|(now, before)| *now && !before);
        self.burning = (burning, if started { 0.0 } else { self.burning.1 + dt });
        let mut emitters = self.scene.emitters;
        self.passes.plume.light(f, f.engine_level, &mut emitters);
        let before = all_light(f);
        f.emitters = emitters;
        let fire: Vec3 = emitters.iter().map(|e| e.intensity).sum();
        let middle: Vec3 = emitters.iter().map(|e| e.position * e.intensity.element_sum()).sum();
        f.fire_light = fire.extend(0.0);
        f.fire_middle = (middle / fire.element_sum().max(1e-9)).extend(0.0);
        for (slot, lamp) in f.lamps.iter_mut().zip(&self.scene.lamps) {
            *slot = *lamp;
            slot.intensity *= seen.stand.floodlights as f32;
        }
        f.floodlights = seen.stand.floodlights as f32;
        f.night = self.night;
        f.lamp_count = self.scene.lamps.len() as u32;
        f.kindled = if before > 0.0 { (all_light(f) / before).clamp(0.1, 10.0) } else { 1.0 };
        f.stirred = (f.stirred * (-dt.max(LEAST_REST) / STIRRED_FOR).exp()).max(f.kindled.log2().abs());
        f.sky_light = Vec3::new(0.8, 0.9, 1.0) * 0.002 * self.night;
    }

    fn expose(&mut self, dt: f32) {
        self.frame.prev_exposure = self.frame.exposure;
        let (shown, goal) = match (self.exposure, self.passes.meter.target()) {
            (Exposure::Fixed(e), _) => (e, e),
            (Exposure::Settled(bias), Some(goal)) => (goal * bias.exp2(), goal * bias.exp2()),
            (Exposure::Eye(bias), Some(goal)) => (self.eye.follow(goal, dt) * bias.exp2(), goal * bias.exp2()),
            // Nothing measured yet: a guess from the lamps' own light.
            (_, None) => (self.exposure_now().max(0.05), f32::MAX),
        };
        self.frame.exposure = shown / HEADROOM;
        self.frame.still_to_close = (goal / shown).min(1.0);
        self.frame.parts_ahead = if self.reduced_flash { 1.0 } else { self.frame.still_to_close };
        self.frame.calmed = f32::from(self.reduced_flash);
    }

    /// What light is multiplied by before the film curve, 1/(cd/m²).
    pub fn exposure_now(&self) -> f32 {
        self.frame.exposure * HEADROOM
    }

    /// Records one picture into `target`.
    pub fn draw(&mut self, encoder: &mut CommandEncoder, camera: &Camera, target: &TextureView) {
        let anew = self.aim(camera);
        self.passes.reduced_flash.on = self.reduced_flash;
        self.view.draw(encoder, &self.gpu, &mut self.passes, [&self.frame_group, &self.mirror_group], &self.scene, (&self.frame, anew), target);
    }

    /// The images the last `draw` left behind, for checks.
    pub fn inside(&self) -> Inside<'_> {
        self.view.inside(&self.frame)
    }

    /// Draws how far hot air bent the last picture's lines of sight, in radians to the right and down, into an
    /// `Rg32Float` image of the picture's size.
    pub fn draw_bend(&mut self, encoder: &mut CommandEncoder, target: &TextureView) {
        self.view.draw_bend(encoder, &self.gpu, &self.passes, &self.frame_group, &self.frame, target);
    }

    /// Points the next picture along `camera`.
    fn aim(&mut self, camera: &Camera) -> Anew {
        let cut = self.camera.is_none_or(|before| before.cuts_to(camera));
        self.camera = Some(*camera);
        let f = &mut self.frame;
        if std::mem::take(&mut self.fresh) || cut {
            f.prev_exposure = 0.0;
        }
        let size = Vec2::new(self.view.size[0] as f32, self.view.size[1] as f32);
        let eye = camera.position.as_vec3();
        let view = glam::camera::rh::view::look_at_mat4(eye, camera.target.as_vec3(), Vec3::Y);
        let aspect = size.x / size.y;
        f.index += 1;
        f.jitter = halton(f.index % 16) * 2.0 / size;
        // After a cut nothing of the pictures before is of any use.
        let new = self.burning.1 < ALL_RAYS || f.prev_exposure <= 0.0;
        let every_ray = self.passes.steam.quality.every_ray || new;
        f.every_ray = u32::from(every_ray);
        f.ray_corner = ray_corner(f.index, every_ray);
        f.prev_view_proj = f.view_proj_steady;
        f.view_proj_steady = projection(camera.fov, aspect, Vec2::ZERO) * view;
        f.view_proj = projection(camera.fov, aspect, f.jitter) * view;
        let anew = keep(f, [&mut self.reflection, &mut self.steam_light], new);
        f.inv_view_proj = inverse(f.view_proj);
        f.camera = eye;
        f.size = size;
        f.pixel_angle = camera.fov / size.y;
        f.haze = HAZE;
        f.local_eye = if matches!(self.exposure, Exposure::Fixed(_)) { 0.0 } else { self.local_eye };
        self.gpu.queue.write_buffer(&self.frame_buffer, 0, bytemuck::bytes_of(f));
        self.gpu.queue.write_buffer(&self.mirror_buffer, 0, bytemuck::bytes_of(&mirrored(f)));
        anew
    }
}

/// The moment that something was last worked out for: its time, s, the exposure and `all_light`.
#[derive(Clone, Copy, Debug, Default)]
struct Kept {
    time: f32,
    exposure: f32,
    light: f32,
}

/// What the next picture has to work out anew, and doesn't keep from the ones before.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Anew {
    reflection: bool,
    steam_light: bool,
}

/// Decides that, and tells the shaders how what is kept differs from now. `all` takes nothing from earlier pictures.
fn keep(f: &mut FrameUniform, [reflection, steam_light]: [&mut Kept; 2], all: bool) -> Anew {
    let now = Kept { time: f.time, exposure: f.exposure, light: all_light(f) };
    // While time stands still, the camera may still move.
    let old = |kept: &Kept, most: f32| all || f.dt <= 0.0 || now.time <= kept.time || now.time - kept.time > most;
    let mut anew = Anew { reflection: old(reflection, STAYS_FRESH), steam_light: old(steam_light, STAYS_FRESH) };
    // Where pictures come fast, the two take turns.
    if anew.reflection && f.dt < STAYS_FRESH && !old(steam_light, 2.0 * STAYS_FRESH) {
        anew.steam_light = false;
    }
    if anew.reflection {
        *reflection = now;
        f.reflected_from = f.view_proj_steady;
    }
    f.reflected = now.exposure / reflection.exposure;
    f.steam_kindled = if steam_light.light > 0.0 { (now.light / steam_light.light).clamp(0.1, 10.0) } else { 1.0 };
    if anew.steam_light {
        *steam_light = now;
    }
    f.steam_lit = now.exposure / steam_light.exposure;
    anew
}

/// How hard the jet blows: chamber pressure over rated, or 0 while no gas leaves the nozzle. In a firing the two begin
/// and end in the same step, because the throat passes gas in proportion to the pressure.
fn jet_strength(engine: &EngineFx) -> f64 {
    if engine.plume.mass_flow > 0.0 { engine.chamber } else { 0.0 }
}

fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Light of the fire and of the lamps together, cd over the three colors.
fn all_light(f: &FrameUniform) -> f32 {
    f.emitters.iter().map(|e| e.intensity).chain(f.lamps.iter().map(|l| l.intensity)).sum::<Vec3>().element_sum()
}

/// How a solid at this temperature glows: its color, brightest channel 1, and that channel's strength in cd/m².
fn glow_of_metal(kelvin: f64) -> Vec4 {
    if kelvin < 800.0 {
        return Vec4::ZERO;
    }
    let light = v3(black_body(kelvin));
    let most = light.max_element();
    (light / most).extend(most)
}

/// The same frame as seen from below the ground, at half size.
fn mirrored(f: &FrameUniform) -> FrameUniform {
    let flip = Mat4::from_scale(Vec3::new(1.0, -1.0, 1.0));
    let view_proj = f.view_proj * flip;
    FrameUniform {
        view_proj,
        inv_view_proj: inverse(view_proj),
        view_proj_steady: f.view_proj_steady * flip,
        prev_view_proj: f.prev_view_proj * flip,
        camera: f.camera * Vec3::new(1.0, -1.0, 1.0),
        size: (f.size * 0.5).ceil(),
        pixel_angle: f.pixel_angle * 2.0,
        mirror: 1.0,
        ..*f
    }
}

/// What group 0 of every pass holds besides the frame: three samplers and the noise tile.
struct Shared {
    clamp: Sampler,
    repeat: Sampler,
    nearest: Sampler,
    noise: TextureView,
}

impl Shared {
    fn new(gpu: &Gpu) -> Shared {
        let sampler = |filter, address| {
            gpu.device.create_sampler(&SamplerDescriptor {
                mag_filter: filter,
                min_filter: filter,
                address_mode_u: address,
                address_mode_v: address,
                address_mode_w: address,
                ..Default::default()
            })
        };
        let n = blue_noise::SIZE as u32;
        let noise =
            gpu.texture("blue noise", [n, n, 1], TextureDimension::D2, TextureFormat::Rgba8Unorm, TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST, 1);
        gpu.upload(&noise, 0, &blue_noise::rgba8(), n * 4);
        Shared {
            clamp: sampler(FilterMode::Linear, AddressMode::ClampToEdge),
            repeat: sampler(FilterMode::Linear, AddressMode::Repeat),
            nearest: sampler(FilterMode::Nearest, AddressMode::ClampToEdge),
            noise: noise.create_view(&Default::default()),
        }
    }

    fn bind(&self, gpu: &Gpu, frame: &Buffer) -> (BindGroupLayout, BindGroup) {
        let binds = [
            Bind::Uniform(frame),
            Bind::Sampler(&self.clamp),
            Bind::Sampler(&self.repeat),
            Bind::SamplerNearest(&self.nearest),
            Bind::Tex(&self.noise, TextureViewDimension::D2),
        ];
        let layout = gpu.layout("frame", ShaderStages::VERTEX_FRAGMENT | ShaderStages::COMPUTE, &binds);
        let group = gpu.bind("frame", &layout, &binds);
        (layout, group)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;

    /// What each of `count` pictures works out anew, `dt` seconds apart, for a fire that is no longer new.
    fn pictures(f: &mut FrameUniform, [reflection, steam_light]: &mut [Kept; 2], dt: f32, count: usize) -> Vec<Anew> {
        let one = |_| {
            f.dt = dt;
            f.time += dt;
            keep(f, [reflection, steam_light], false)
        };
        (0..count).map(one).collect()
    }

    fn start() -> (FrameUniform, [Kept; 2]) {
        (FrameUniform::zeroed(), [Kept::default(); 2])
    }

    #[test]
    fn at_60_pictures_a_second_each_works_out_all() {
        let (mut f, mut kept) = start();
        let all = pictures(&mut f, &mut kept, 1.0 / 60.0, 60);
        assert!(all.iter().all(|anew| anew.reflection && anew.steam_light), "{all:?}");
    }

    #[test]
    fn faster_pictures_take_turns_and_nothing_gets_old() {
        for rate in [144, 240, 500] {
            let (mut f, mut kept) = start();
            let dt = 1.0 / rate as f32;
            pictures(&mut f, &mut kept, dt, 8);
            for _ in 0..rate {
                let anew = pictures(&mut f, &mut kept, dt, 1)[0];
                assert!(!(anew.reflection && anew.steam_light), "one of {rate} pictures a second did both");
                let oldest = kept.iter().map(|kept| f.time - kept.time).fold(0.0, f32::max);
                assert!(oldest < 2.0 * STAYS_FRESH, "{oldest} s old at {rate} pictures a second");
            }
        }
    }

    /// The camera still moves then, and the reflection with it.
    #[test]
    fn all_is_worked_out_anew_while_time_stands_still() {
        let (mut f, mut kept) = start();
        for count in 10..16 {
            pictures(&mut f, &mut kept, 1.0 / 240.0, count);
            let still = pictures(&mut f, &mut kept, 0.0, 3);
            assert!(still.iter().all(|anew| anew.reflection && anew.steam_light), "{still:?}");
        }
    }

    #[test]
    fn what_is_kept_follows_the_exposure_and_the_light() {
        let (mut f, mut kept) = start();
        f.exposure = 1.0;
        f.emitters[0].intensity = Vec3::ONE;
        pictures(&mut f, &mut kept, 1.0 / 60.0, 2);
        f.exposure = 0.5;
        f.emitters[0].intensity = Vec3::splat(3.0);
        let next = pictures(&mut f, &mut kept, 1.0 / 500.0, 1)[0];
        assert_eq!(next, Anew { reflection: false, steam_light: false });
        assert_eq!([f.reflected, f.steam_lit, f.steam_kindled], [0.5, 0.5, 3.0]);
    }
}
