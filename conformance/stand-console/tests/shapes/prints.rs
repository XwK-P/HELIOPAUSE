//! CON-01, as far as one machine can tell: nothing that was built before or beside a shape may change it. Whether other
//! machines agree is asked by `conformance/same-bits`.

use std::sync::Mutex;
use std::time::Duration;

use conformance_register::report;
use conformance_stand_console::articles::DESIGNS;
use conformance_stand_console::dice::Dice;
use conformance_stand_console::prints::{NOT_BUILT, PARTS, Prints, by_hand, from_the_pack, print};
use helio_shape::article::ShapeDef;

const THREADS: u64 = 8;

/// How many prints come out otherwise than in the first round, in which each shape is built in order: once from the coarsest
/// level to the finest and twice each, once each part alone, and once by several workers at a time that take different times. What
/// isn't built in the first round counts too.
fn that_differ(shapes: &[(String, ShapeDef)]) -> f64 {
    let first: Vec<Prints> = shapes.iter().map(|(_, shape)| [0, 1, 2, 3, 4, 5].map(|part| print(shape, part))).collect();
    let mut wrong = first.iter().map(|parts| parts.iter().filter(|print| *print == NOT_BUILT).count()).sum::<usize>();
    for ((_, shape), first) in shapes.iter().zip(&first).rev() {
        for part in (0..PARTS.len()).rev() {
            wrong += [print(shape, part), print(shape, part)].iter().filter(|print| **print != first[part]).count();
        }
    }
    let differ = Mutex::new(0);
    std::thread::scope(|scope| {
        for worker in 0..THREADS {
            let (first, differ) = (&first, &differ);
            scope.spawn(move || {
                let mut dice = Dice::new(worker);
                for _ in 0..shapes.len() {
                    let (shape, part) = (dice.whole(0, shapes.len() as i64 - 1) as usize, dice.whole(0, 5) as usize);
                    std::thread::sleep(Duration::from_micros(dice.whole(0, 500) as u64));
                    if print(&shapes[shape].1, part) != first[shape][part] {
                        *differ.lock().expect("no other thread has failed") += 1;
                    }
                }
            });
        }
    });
    (wrong + differ.into_inner().expect("no thread has failed")) as f64
}

#[test]
fn shapes_by_hand() {
    report("CON-01", "shapes by hand: parts that come out otherwise in another order or beside others", that_differ(&by_hand()));
}

/// The supplied engine and the two supplied tanks. The other nine engines of the list differ from it in their numbers only.
#[test]
fn shapes_from_the_pack() {
    let mut all = from_the_pack();
    all.retain(|(name, _)| name.starts_with("tank") || name.ends_with(DESIGNS[0].name)); // not a limit: which of them
    report("CON-01", "shapes from the pack: parts that come out otherwise in another order or beside others", that_differ(&all));
}
