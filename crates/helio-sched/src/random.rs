//! Random flights, computed twice: in one go, and in pieces of any length and effort with saves and copies in between.

use super::tests::{EAGER, PROBE, begin};
use super::*;

struct Random(u64);

impl Random {
    /// Below n. Xorshift, which is good enough to pick cases.
    fn below(&mut self, n: i64) -> i64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 1) as i64 % n
    }
}

/// All events and stops up to a time.
fn fly(runner: &mut Runner, until: SimTime, data: &Arc<StaticData>, effort: Effort) -> (Vec<Event>, Vec<Progress>) {
    let mut stops = Vec::new();
    loop {
        match runner.advance(until, data, effort, &OneThread) {
            Progress::Reached(_) => return (runner.take_history().events, stops),
            Progress::RanOutOfEffort(_) => {}
            stop => stops.push(stop),
        }
    }
}

/// Commands for any time of a flight, and often for one at which something happens or right beside it.
fn commands(random: &mut Random, start: SimTime, end: SimTime, told: &[Event]) -> Vec<Stamped> {
    let mut seqs = [0; 2];
    let mut all: Vec<(SimTime, Command)> = (0..random.below(6))
        .map(|_| {
            let near = told.get(random.below(told.len() as i64 + 1) as usize).map(|event| event.at.plus_ticks((random.below(3) - 1) * GRID_TICKS));
            let time = near.unwrap_or(start.plus_ticks(random.below(end.since(start).0)));
            let origin = [None, Some(BodyId(0)), Some(BodyId(1)), Some(BodyId(2))][random.below(4) as usize];
            let hold = Command::HoldOrigin { craft: ObjectId(PROBE.0 + random.below(3) as u64), origin };
            (time.max(start.plus_ticks(1)), if random.below(4) == 0 { Command::AllowCampaign(random.below(2) == 0) } else { hold })
        })
        .collect();
    all.sort_by_key(|(at, _)| *at);
    let stamp = |(at, cmd)| {
        let source = random.below(2) as usize;
        seqs[source] += 1;
        Stamped { at, source: SourceId(source as u32), seq: seqs[source] - 1, cmd }
    };
    all.into_iter().map(stamp).collect()
}

/// RUN-01, RUN-02, RUN-04 and RUN-18 for coasting craft.
#[test]
fn how_a_flight_is_computed_changes_nothing() {
    let random = &mut Random(0x9E37_79B9_7F4A_7C15);
    let mut events = 0;
    for flight in 0..300 {
        let start = SimTime(random.below(3 * GRID_TICKS));
        let places: Vec<(f64, f64)> = (0..1 + random.below(3)).map(|_| (random.below(9_000_000) as f64, random.below(6_000_000) as f64)).collect();
        let end = start.plus(SimDuration::from_seconds(12_000)).ceil_to_grid();
        let (whole, data) = begin(start, &places);
        let (told, _) = fly(&mut whole.fork(), end, &data, EAGER);
        let commands = commands(random, start, end, &told);
        let (mut whole, mut pieces) = (whole.fork(), whole);
        commands.iter().for_each(|command| whole.apply(command.clone()).expect("it is well formed"));
        let whole_told = fly(&mut whole, end, &data, EAGER);

        let mut sent = commands.into_iter().peekable();
        let mut told = (Vec::new(), Vec::new());
        while pieces.world().clock < end {
            let clock = pieces.world().clock;
            let far = [2 * GRID_TICKS, 100_000_000, 60_000_000_000][random.below(3) as usize];
            let until = clock.plus_ticks(1 + random.below(far)).ceil_to_grid().min(end);
            // Each command is sent in the last moment.
            while let Some(command) = sent.next_if(|command| command.at <= until) {
                pieces.apply(command).expect("it is well formed");
            }
            let effort = Effort { passes: [1, 2, u32::MAX][random.below(3) as usize], look_ahead: SimDuration(random.below(4) * random.below(far)) };
            let more = fly(&mut pieces, until, &data, effort);
            assert!(
                more.0.iter().all(|event| event.at > clock && event.at <= until || event.what == What::Refused(Refusal::NoSuchThing) && event.at == clock),
                "flight {flight}"
            );
            told.0.extend(more.0);
            told.1.extend(more.1);
            pieces = if random.below(2) == 0 { Runner::new(pieces.world().clone()) } else { pieces.fork() };
        }
        assert_eq!(told, whole_told, "flight {flight}");
        assert_eq!(pieces.hash(), whole.hash(), "flight {flight}");
        events += told.0.len();
    }
    assert!(events > 500, "{events} events are too few to say anything");
}
