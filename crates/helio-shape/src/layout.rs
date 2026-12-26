//! The numbers that the steam, the light and the cameras need to agree on.

/// Meters, y up, origin on the ground under the nozzle. The exhaust leaves toward +x.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandLayout {
    /// Center of the nozzle exit.
    pub nozzle_exit: [f64; 3],
    /// Where the jet's axis meets the deflector, whose face stands at 45 degrees there. The free jet
    /// between the two is 9 exit diameters long, 4.32 m.
    pub impact: [f64; 3],
    /// Center of the opening the deflected exhaust leaves through, and its half width and height.
    pub bucket_exit: [f64; 3],
    pub bucket_half_size: [f64; 2],
    /// The concrete trench the exhaust runs along: x range, half width, depth of its floor.
    pub trench_x: [f64; 2],
    pub trench_half_width: f64,
    pub trench_floor: f64,
    /// Top of its walls at the near and the far end, on the side of the cameras (+z) and on the other. The first
    /// is low, so that the exhaust stays in view.
    pub trench_walls: [[f64; 2]; 2],
    /// Top of the engine deck.
    pub deck: f64,
    /// Half the tower's width.
    pub tower_half: f64,
    pub tower_top: f64,
    /// Center of the liquid oxygen tank's vent.
    pub vent: [f64; 3],
    /// Mouth of the turbine's exhaust pipe, which blows straight down.
    pub turbine_exhaust: [f64; 3],
    /// Eye point of the camera inside the bunker, looking at the stand through the slit.
    pub bunker_eye: [f64; 3],
}

impl Default for StandLayout {
    fn default() -> Self {
        StandLayout {
            nozzle_exit: [0.0, 6.32, 0.0],
            impact: [0.0, 2.0, 0.0],
            bucket_exit: [2.6, 0.9, 0.0],
            bucket_half_size: [0.9, 1.3],
            trench_x: [2.6, 16.0],
            trench_half_width: 2.2,
            trench_floor: -0.2,
            trench_walls: [[0.27, 0.22], [1.45, 0.95]],
            deck: 9.0,
            tower_half: 3.4,
            tower_top: 18.0,
            vent: [1.2, 17.0, 0.6],
            turbine_exhaust: [1.45, 5.91, -1.25],
            bunker_eye: [-75.0, 2.5, 130.0],
        }
    }
}
