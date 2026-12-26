//! Everything that one listener in one place hears, in pascals.

use crate::acoustics::{AirFilter, Place, site};
use crate::bunker::Bunker;
use crate::dsp::Stereo;
use crate::echo::{Echo, SURFACES};
use crate::jet::Jet;
use crate::machinery::Machinery;
use crate::night::Night;
use crate::pulse::Pulse;
use crate::shots::Shots;
use crate::timeline::Timeline;
use crate::water::Water;

pub struct Voice {
    pub place: Place,
    pub night: Night,
    jet: Jet,
    pulse: Pulse,
    machinery: Machinery,
    water: Water,
    shots: Shots,
    echo: Echo,
    air: AirFilter,
    bunker: Bunker,
    /// The next event to arrive straight from the stand, and by way of each surface.
    direct: u64,
    returning: [u64; SURFACES.len()],
    rate: f32,
}

impl Voice {
    pub fn new(rate: f32) -> Self {
        Voice {
            place: Place::default(),
            night: Night::new(rate),
            jet: Jet::new(rate),
            pulse: Pulse::new(rate),
            machinery: Machinery::new(rate),
            water: Water::new(rate),
            shots: Shots::new(rate),
            echo: Echo::new(rate),
            air: AirFilter::new(rate),
            bunker: Bunker::new(rate),
            direct: 0,
            returning: [0; SURFACES.len()],
            rate,
        }
    }

    /// Starts listening somewhere, as if from the middle of whatever is going on. Allocates nothing.
    pub fn begin(&mut self, timeline: &Timeline, place: Place) {
        self.place = place;
        self.jet.silence();
        self.bunker.silence(place.indoors);
        self.pulse = Pulse::new(self.rate);
        self.machinery = Machinery::new(self.rate);
        self.water = Water::new(self.rate);
        self.shots = Shots::new(self.rate);
        self.echo = Echo::new(self.rate);
        self.air = AirFilter::new(self.rate);
        self.direct = timeline.event_cursor(place.delay(site::NOZZLE));
        self.returning = SURFACES.each_ref().map(|surface| timeline.event_cursor(surface.delay(&place)));
    }

    pub fn render(&mut self, timeline: &Timeline, out: &mut Stereo) {
        let place = self.place;
        let sent = timeline.read(place.delay(site::NOZZLE));
        self.start_events(timeline);
        self.machinery.render(&sent, &place, out);
        self.water.render(&sent, &place, out);
        self.shots.render(out);
        self.air.tune(&place, Jet::distance(&place));
        self.air.apply(&mut out.left, &mut out.right);
        self.jet.render(timeline, &place, out);
        self.pulse.render(timeline, &place, out);
        self.echo.render(timeline, &place, out);
        self.bunker.apply(place.indoors, out);
        self.night.render(&place, out);
    }

    fn start_events(&mut self, timeline: &Timeline) {
        let place = &self.place;
        let straight = place.delay(site::NOZZLE);
        let path = place.path(site::NOZZLE);
        while let Some(event) = timeline.next_event(&mut self.direct, straight) {
            let shelter = if event.kind.is_small() { place.shelter(site::NOZZLE) } else { 1.0 };
            let gains = (path.left * place.pressure * shelter, path.right * place.pressure * shelter);
            self.shots.start(event.kind, event.strength, gains, 1.0);
        }
        for (surface, cursor) in SURFACES.iter().zip(&mut self.returning) {
            while let Some(event) = timeline.next_event(cursor, surface.delay(place)) {
                if event.kind.is_small() {
                    continue;
                }
                let ((left, right), dull) = surface.event(place);
                self.shots.start(event.kind, event.strength, (left * place.pressure, right * place.pressure), dull);
            }
        }
    }
}
