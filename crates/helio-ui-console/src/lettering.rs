//! How much room words take. The face is `helio-ui`'s, and its own tables say how large each letter is.

use helio_ui::TEXT_FONT;

use crate::geometry::{Point, Rect};

/// Words in one line, where they stand.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub words: String,
    /// Holds every letter, and at least the height of a capital.
    pub place: Rect,
    /// The height of a capital, in pixels.
    pub capital: f64,
    /// Where the first letter starts, on the line that the letters stand on.
    pub start: Point,
}

impl Line {
    pub fn moved(self, by: Point) -> Line {
        Line { place: self.place.moved(by), start: [self.start[0] + by[0], self.start[1] + by[1]], ..self }
    }

    /// Moved so that its place has its middle here.
    pub fn centered(self, [x, y]: Point) -> Line {
        let by = [x - self.place.left - self.place.width / 2.0, y - self.place.top - self.place.height / 2.0];
        self.moved(by)
    }
}

/// The least width of a letter's place, as a share of a capital's height. Marks such as a comma are narrower than this.
const NARROWEST: f64 = 0.4;

/// The part of a TrueType file that says how large its letters are. Distances in it are in units of the face.
pub struct Face {
    data: &'static [u8],
    /// Where the tables start. `map` is the one from characters to letters, for the characters of the first plane.
    map: usize,
    advances: usize,
    places: usize,
    outlines: usize,
    /// Whether the places of the outlines are written in full. Otherwise they are written as half of what they are.
    far: bool,
    /// How many letters have a width of their own. The rest have that of the last.
    widths: usize,
    capital: f64,
}

/// A letter's outline from left to right and from the lowest point to the highest, up from the line it stands on.
struct Extent {
    left: f64,
    right: f64,
    low: f64,
    high: f64,
}

impl Face {
    /// The face of every label and figure.
    pub fn new() -> Face {
        let mut face = Face { data: TEXT_FONT, map: 0, advances: 0, places: 0, outlines: 0, far: false, widths: 0, capital: 0.0 };
        let table = |tag: &[u8; 4]| {
            let entry = (0..face.whole(4)).map(|n| 12 + 16 * n).find(|&at| face.data[at..at + 4] == *tag);
            face.long(entry.expect("the face has every table") + 8)
        };
        let [maps, header] = [table(b"cmap"), table(b"hhea")];
        let (advances, places, outlines, capital) = (table(b"hmtx"), table(b"loca"), table(b"glyf"), face.signed(table(b"OS/2") + 88));
        let far = face.whole(table(b"head") + 50) == 1;
        let map = (0..face.whole(maps + 2)).map(|n| maps + face.long(maps + 8 + 8 * n)).find(|&at| face.whole(at) == 4);
        (face.map, face.widths) = (map.expect("the face has a map of the first plane"), face.whole(header + 34));
        (face.advances, face.places, face.outlines, face.far, face.capital) = (advances, places, outlines, far, capital);
        face
    }

    /// Words in capitals of this height, with the first letter at the origin.
    pub fn line(&self, words: &str, capital: f64) -> Line {
        let scale = capital / self.capital;
        // It is as high as a capital even if every letter is lower.
        let (mut at, mut whole) = (0.0, Extent { left: 0.0, right: 0.0, low: 0.0, high: self.capital });
        for letter in words.chars().map(|c| self.letter(c)) {
            if let Some(Extent { left, right, low, high }) = self.extent(letter) {
                whole = Extent { left: whole.left.min(at + left), right: whole.right.max(at + right), low: whole.low.min(low), high: whole.high.max(high) };
            }
            at += self.advance(letter);
        }
        let least = NARROWEST * capital * words.chars().count() as f64;
        let width = ((whole.right.max(at) - whole.left) * scale).max(least);
        // Rounding never makes it lower than a capital.
        let [over, under] = [whole.high - self.capital, -whole.low].map(|more| more * scale);
        let place = Rect { left: whole.left * scale, top: -capital - over, width, height: capital + over + under };
        Line { words: words.into(), place, capital, start: [0.0, 0.0] }
    }

    /// The number of a character's letter. A character that the face doesn't have gets letter 0, an empty box.
    fn letter(&self, c: char) -> usize {
        let Ok(c) = u16::try_from(u32::from(c)) else { return 0 };
        let c = usize::from(c);
        let twice = self.whole(self.map + 6);
        let part = |n: usize, row: usize| self.map + 14 + row * twice + if row > 0 { 2 } else { 0 } + 2 * n;
        let Some(n) = (0..twice / 2).find(|&n| self.whole(part(n, 0)) >= c) else { return 0 };
        let (first, shift, jump) = (self.whole(part(n, 1)), self.whole(part(n, 2)), self.whole(part(n, 3)));
        if first > c {
            return 0;
        }
        let letter = if jump == 0 { c } else { self.whole(part(n, 3) + jump + 2 * (c - first)) };
        if letter == 0 { 0 } else { (letter + shift) % 0x1_0000 }
    }

    fn advance(&self, letter: usize) -> f64 {
        self.whole(self.advances + 4 * letter.min(self.widths - 1)) as f64
    }

    /// Nothing for a letter without an outline, such as a space.
    fn extent(&self, letter: usize) -> Option<Extent> {
        let [at, end] = [letter, letter + 1].map(|n| if self.far { self.long(self.places + 4 * n) } else { 2 * self.whole(self.places + 2 * n) });
        let side = |n: usize| self.signed(self.outlines + at + 2 * n);
        (at < end).then(|| Extent { left: side(1), low: side(2), right: side(3), high: side(4) })
    }

    fn whole(&self, at: usize) -> usize {
        usize::from(u16::from_be_bytes([self.data[at], self.data[at + 1]]))
    }

    fn signed(&self, at: usize) -> f64 {
        f64::from(i16::from_be_bytes([self.data[at], self.data[at + 1]]))
    }

    fn long(&self, at: usize) -> usize {
        self.whole(at) << 16 | self.whole(at + 2)
    }
}

/// Words broken at their spaces into as few lines as fit this width. A word that is wider stands alone.
pub fn wrapped(face: &Face, words: &str, capital: f64, width: f64) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    for word in words.split(' ') {
        let longer = lines.last().map(|line| face.line(&format!("{} {word}", line.words), capital));
        match longer.filter(|line| line.place.width <= width) {
            Some(line) => *lines.last_mut().expect("it was made longer") = line,
            None => lines.push(face.line(word, capital)),
        }
    }
    lines
}

/// The least width at which words need no more than this many lines.
pub fn narrowest(face: &Face, words: &str, capital: f64, lines: usize) -> f64 {
    let all: Vec<&str> = words.split(' ').collect();
    let runs = (0..all.len()).flat_map(|from| (from + 1..=all.len()).map(move |to| from..to));
    let fits = |width: &f64| {
        let broken = wrapped(face, words, capital, *width);
        broken.len() <= lines && broken.iter().all(|line| line.place.width <= *width)
    };
    runs.map(|run| face.line(&all[run].join(" "), capital).place.width).filter(fits).fold(f64::INFINITY, f64::min)
}
