//! Whether every machine calculates our flights alike, to the last bit (docs/tech/07, section 3).
//!
//! `fly` flies them on one machine and writes every answer to a file, a sheet. `compare` reads the sheets of several
//! machines and names what differs.

pub mod compare;
pub mod firing;
pub mod flights;
pub mod machine;
pub mod maths;
pub mod recorded;
pub mod shapes;
pub mod sheet;

use sheet::Answer;

/// Every answer of this machine: the flights, the firing, the shapes and the functions. It takes about a minute, building included.
pub fn answers() -> Result<Vec<Answer>, String> {
    let helio = machine::helio()?;
    let jobs = flights::jobs(&helio).into_iter().chain(firing::jobs(&helio)).chain(shapes::jobs()).chain(maths::jobs());
    // Side by side, and told in the same order on every machine.
    let done: Vec<Result<Vec<Answer>, String>> = std::thread::scope(|scope| {
        let running: Vec<_> = jobs.map(|job| scope.spawn(job)).collect();
        running.into_iter().map(|job| job.join().unwrap_or_else(|_| Err("a flight broke off".into()))).collect()
    });
    let done: Vec<Vec<Answer>> = done.into_iter().collect::<Result<_, String>>()?;
    Ok(done.concat())
}
