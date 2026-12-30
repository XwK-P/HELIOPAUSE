//! ENV, as far as a place on the ground needs it.

/// The air at one place and moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Air {
    pub pressure: f64,
    pub temperature: f64,
    pub density: f64,
    pub sound_speed: f64,
    /// Of what the air could hold, from 0 to 1.
    pub relative_humidity: f64,
    /// To the east and to the north, m/s.
    pub wind: [f64; 2],
    /// Of the ground, K.
    pub ground_temperature: f64,
}
