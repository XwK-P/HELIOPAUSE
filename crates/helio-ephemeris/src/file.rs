//! Reads `tables/planets.bin`, whose README describes the format.

use alloc::vec::Vec;

use helio_math::chebyshev::TERMS;
use helio_time::{SimDuration, SimTime, TICKS_PER_DAY};

use crate::rotation::{Rotation, Term};
use crate::table::{Series, Table};

/// Why a file is no table of the planets that this version can use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WrongFile(pub &'static str);

/// 0h TDB on 1 January 1951 and on 1 January 2150.
pub const FIRST: SimTime = SimTime(-15_463_440_000_000_000);
pub const LAST: SimTime = SimTime(47_335_536_000_000_000);
/// Tenths of a millimeter would be finer than DE440 knows anything, and this is 2⁻¹³ m, so multiplying by it is exact.
const STEP: f64 = 1.0 / 8192.0;
const VERSION: u32 = 1;
/// The segment of each table in hundredths of a day (ORB-M1), in the order of the file.
const SEGMENTS: [i64; 11] = [2500, 630, 1870, 1520, 3440, 11250, 11250, 18750, 25000, 25000, 455];

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn bytes(&mut self, count: usize) -> Result<&'a [u8], WrongFile> {
        let (taken, rest) = self.0.split_at_checked(count).ok_or(WrongFile("The file ends too early."))?;
        self.0 = rest;
        Ok(taken)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], WrongFile> {
        let mut to = [0; N];
        to.copy_from_slice(self.bytes(N)?);
        Ok(to)
    }

    fn count(&mut self) -> Result<u32, WrongFile> {
        self.array().map(u32::from_le_bytes)
    }

    fn whole(&mut self) -> Result<i64, WrongFile> {
        self.array().map(i64::from_le_bytes)
    }

    fn numbers<const N: usize>(&mut self) -> Result<[f64; N], WrongFile> {
        let mut to = [0.0; N];
        for x in &mut to {
            *x = f64::from_le_bytes(self.array()?);
        }
        if to.iter().all(|x| x.is_finite()) { Ok(to) } else { Err(WrongFile("A rotation holds something that is not a number.")) }
    }

    fn rotation(&mut self) -> Result<Rotation, WrongFile> {
        let count = self.count()?;
        let [right_ascension, declination, meridian] = [self.numbers()?, self.numbers()?, self.numbers()?];
        let mut terms = Vec::new();
        for _ in 0..count {
            let angle = self.numbers()?;
            let [right_ascension, declination, meridian] = self.numbers()?;
            terms.push(Term { angle, right_ascension, declination, meridian });
        }
        Ok(Rotation { right_ascension, declination, meridian, terms })
    }

    fn series(&mut self, widths: &[u8; TERMS]) -> Result<Series, WrongFile> {
        let mut series = [[0.0; TERMS]; 3];
        for axis in &mut series {
            for (c, width) in axis.iter_mut().zip(widths) {
                *c = coefficient(self.bytes(usize::from(*width))?);
            }
        }
        Ok(series)
    }
}

/// A signed whole number of steps, the lowest byte first. It becomes a double by one rounding to the nearest and one exact
/// multiplication. Pluto's reach past 2⁵³.
fn coefficient(bytes: &[u8]) -> f64 {
    let sign = if bytes.last().is_some_and(|b| *b > 127) { -1 } else { 0 };
    let whole = bytes.iter().rev().fold(sign, |high: i64, b| high << 8 | i64::from(*b));
    whole as f64 * STEP
}

/// The tables and the rotations, each in the order of the file.
pub fn read(file: &[u8]) -> Result<(Vec<Table>, Vec<Rotation>), WrongFile> {
    let mut file = Reader(file);
    if file.bytes(8)? != b"HELIOEPH" || file.count()? != VERSION {
        return Err(WrongFile("This is no table of the planets, or one of another version."));
    }
    if [file.whole()?, file.whole()?] != [FIRST.0, LAST.0] {
        return Err(WrongFile("The table covers another time."));
    }
    let mut widths = Vec::new();
    for hundredths in SEGMENTS {
        let length = hundredths * (TICKS_PER_DAY / 100);
        let count = (LAST.0 - FIRST.0 + length - 1) / length;
        if (file.whole()?, i64::from(file.count()?)) != (length, count) {
            return Err(WrongFile("The segments are not those of ORB-M1."));
        }
        let width = file.array::<TERMS>()?;
        if width.iter().any(|w| !(1..=8).contains(w)) {
            return Err(WrongFile("A coefficient has no size that a whole number has."));
        }
        widths.push((length, count, width));
    }
    let mut rotations = Vec::new();
    for _ in SEGMENTS {
        rotations.push(file.rotation()?);
    }
    let mut tables = Vec::new();
    for (length, count, width) in widths {
        let mut segments = Vec::with_capacity(count as usize);
        for _ in 0..count {
            segments.push(file.series(&width)?);
        }
        tables.push(Table::new(FIRST, SimDuration(length), segments));
    }
    if file.0.is_empty() { Ok((tables, rotations)) } else { Err(WrongFile("The file goes on after its end.")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_whole_numbers_of_any_size() {
        assert_eq!(coefficient(&[0x00, 0x20]), 1.0);
        assert_eq!(coefficient(&[0xff]), -STEP);
        assert_eq!(coefficient(&[0x00, 0x80]), -4.0);
        // Past 2⁵³ the nearest double is taken.
        assert_eq!(coefficient(&((1_i64 << 60) + 1).to_le_bytes()), 2.0_f64.powi(47));
    }
}
