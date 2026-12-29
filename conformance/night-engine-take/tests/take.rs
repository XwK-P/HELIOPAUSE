//! ART-10: the whole take is safe to watch. The film with reduced flash is in `conformance/night-engine-reduced-flash`.

use conformance_night_engine_look::check;
use conformance_night_engine_look::take::{Seeing, film, in_order};
use conformance_register::{not_here, report};

#[test]
fn the_take_is_safe_to_watch() {
    let missing = |why: &str| not_here("ART-10", "most flashes in any second of the take", why);
    check("the_take_is_safe_to_watch", missing, |_| {
        report("ART-10", "most flashes in any second of the take", in_order(film(Seeing::Usual)).flashes());
    });
}
