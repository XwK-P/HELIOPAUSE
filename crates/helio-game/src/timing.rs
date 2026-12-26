//! Where a frame's processor time goes: into our renderer, into everything else, or into waiting.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use bevy::prelude::*;
use bevy::render::renderer::render_system;
use bevy::render::view::window::{create_surfaces, prepare_windows};
use bevy::render::{Render, RenderApp, RenderSystems};

#[derive(Clone, Copy, Debug, Default)]
struct Clock {
    busy_since: Option<Instant>,
    waiting_since: Option<Instant>,
    waited: f32,
    /// Busy time of the last whole frame, s.
    last: f32,
}

/// Shared by Bevy's two worlds.
#[derive(Resource, Clone, Default)]
pub struct Timing(Arc<Mutex<Clock>>);

impl Timing {
    fn with<T>(&self, f: impl FnOnce(&mut Clock) -> T) -> T {
        f(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Processor time of the last whole frame without waiting for the screen, our renderer included, s.
    pub fn busy_seconds(&self) -> f32 {
        self.with(|c| c.last)
    }
}

pub struct TimingPlugin;

impl Plugin for TimingPlugin {
    fn build(&self, app: &mut App) {
        let timing = Timing::default();
        app.insert_resource(timing.clone()).add_systems(First, begin);
        let render = app.sub_app_mut(RenderApp);
        render.insert_resource(timing);
        // Only the wait for the screen's next picture, or for the graphics card without a window, lies between these two, and none of Bevy's own preparation.
        let begin_wait = begin_wait.in_set(RenderSystems::PrepareViews).after(create_surfaces).before(prepare_windows);
        render.add_systems(Render, (begin_wait, end_wait.after(prepare_windows), end.after(render_system)));
    }
}

fn begin(timing: Res<Timing>) {
    timing.with(|c| c.busy_since = Some(Instant::now()));
}

pub fn begin_wait(timing: Res<Timing>) {
    timing.with(|c| c.waiting_since = Some(Instant::now()));
}

pub fn end_wait(timing: Res<Timing>) {
    timing.with(|c| c.waited = c.waiting_since.take().map_or(0.0, |t| t.elapsed().as_secs_f32()));
}

fn end(timing: Res<Timing>) {
    timing.with(|c| {
        let whole = c.busy_since.take().map_or(0.0, |t| t.elapsed().as_secs_f32());
        c.last = (whole - c.waited).max(0.0);
    });
}
