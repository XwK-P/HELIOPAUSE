//! Prints the unmixed core of a jet as a table, for plotting.
use helio_packets::Plume;
use helio_render_plume::inviscid::{Wear, march};

fn main() {
    let ratio: f64 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(0.8);
    let jet = Plume {
        exit_radius: 0.2,
        separation_radius: 0.2,
        exit_pressure: ratio * 101_325.0,
        exit_temperature: 1900.0,
        exit_mach: 2.4,
        gamma: 1.22,
        gas_constant: 360.0,
        mass_flow: 45.0,
        ambient_pressure: 101_325.0,
        ..Default::default()
    };
    let started = std::time::Instant::now();
    let slices = march(&jet, 4.6, 460, Wear::JET);
    eprintln!("{:.3} s", started.elapsed().as_secs_f64());
    for s in &slices {
        let row: Vec<String> = s.cells.iter().map(|c| format!("{:.4}", c.p / 101_325.0)).collect();
        println!("{:.3},{:.4},{}", s.x, s.edge, row.join(","));
    }
}
