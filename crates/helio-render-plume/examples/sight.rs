//! Prints what a camera sees along the jet's axis from the side: light from the core and from the whole.
use helio_packets::Plume;
use helio_render_plume::table::{ACROSS, ALONG, JetTable};
fn main() {
    let rated = Plume { exit_radius: 0.205, separation_radius: 0.205, exit_pressure: 1.084e5, exit_temperature: 2116.0, exit_angle: 0.244, exit_mach: 2.452,
        exit_velocity: 2249.0, gamma: 1.139, gas_constant: 349.0, ambient_pressure: 101_325.0, mass_flow: 42.94, ..Default::default() };
    let t = JetTable::new(&rated, 4.6);
    let level = 14;
    for i in (0..ALONG).step_by(8) {
        let x = (i as f64 + 0.5) * t.length / ALONG as f64;
        let dr = (t.radius[0] + t.radius[1] * x) / ACROSS as f64;
        let mut core = 0.0; let mut all = 0.0;
        for j in 0..ACROSS {
            let g = t.texels[level * ALONG * ACROSS + j * ALONG + i][1] as f64 * 2.0 * dr;
            all += g; if (j as f64) * dr < 0.12 { core += g; }
        }
        println!("{x:.2}  all {all:9.0}  core {core:9.0}  {}", "#".repeat((all / 1500.0) as usize));
    }
}
