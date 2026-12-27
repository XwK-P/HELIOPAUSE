//! Turns marks into SVG.

use std::fmt::Write;

use helio_ui_console::{Color, Mark, Point, Rect, Shape, Stroke};

pub fn drawn(marks: &[Mark]) -> String {
    let size = marks.iter().find_map(|m| if let Shape::Fill(place) = &m.shape { Some(*place) } else { None }).unwrap_or_default();
    let mut svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\">\n", size.width, size.height);
    for mark in marks {
        svg += &shape(&mark.shape, &color(mark.color));
        svg.push('\n');
    }
    svg + "</svg>\n"
}

fn color(color: Color) -> String {
    color.on_dark().iter().fold("#".to_owned(), |text, part| format!("{text}{part:02x}"))
}

fn shape(shape: &Shape, color: &str) -> String {
    let stroked = |points: &str, width: f64| format!("<path d=\"{points}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\"/>");
    match shape {
        Shape::Line { ends: [x1, y1, x2, y2], stroke } => {
            let long = (x2 - x1).hypot(y2 - y1);
            let beside = |[x, y]: Point, by: f64| [x + (y2 - y1) / long * by, y - (x2 - x1) / long * by];
            let [start, end] = [[*x1, *y1], [*x2, *y2]];
            match *stroke {
                Stroke::Solid { width } => stroked(&path(&[start, end]), width),
                Stroke::Doubled { width, apart } => {
                    [0.5, -0.5].map(|side| stroked(&path(&[beside(start, side * apart), beside(end, side * apart)]), width)).concat()
                }
                Stroke::Hollow { width, base } => {
                    let ground = self::color(Color::Ground);
                    let points = path(&[beside(start, base / 2.0), end, beside(start, -base / 2.0)]);
                    format!("<path d=\"{points}Z\" fill=\"{ground}\" stroke=\"{color}\" stroke-width=\"{width}\"/>")
                }
            }
        }
        Shape::Arc { center: [x, y], radius, from, to, width } => {
            let [start, end] = [from, to].map(|angle| [x + radius * angle.cos(), y + radius * angle.sin()]);
            let is_large = u8::from(to - from > std::f64::consts::PI);
            stroked(&format!("M{} {}A{radius} {radius} 0 {is_large} 1 {} {}", start[0], start[1], end[0], end[1]), *width)
        }
        Shape::Paths { paths, width } | Shape::Framed { paths, width, .. } => stroked(&paths.iter().map(|points| path(points)).collect::<String>(), *width),
        Shape::Area(corners) => format!("<path d=\"{}Z\" fill=\"{color}\"/>", path(corners)),
        Shape::Fill(Rect { left, top, width, height }) => format!("<rect x=\"{left}\" y=\"{top}\" width=\"{width}\" height=\"{height}\" fill=\"{color}\"/>"),
        Shape::Text(line) => {
            let words = line.words.replace('&', "&amp;").replace('<', "&lt;");
            // B612's capitals are three quarters of its size.
            let (size, [x, y]) = (line.capital / 0.75, line.start);
            format!("<text x=\"{x}\" y=\"{y}\" font-family=\"B612\" font-size=\"{size}\" style=\"font-kerning:none\" fill=\"{color}\">{words}</text>")
        }
    }
}

fn path(points: &[Point]) -> String {
    points.iter().enumerate().fold(String::new(), |mut text, (n, [x, y])| {
        // Writing to a text never fails.
        let _ = write!(text, "{}{x} {y}", if n == 0 { 'M' } else { 'L' });
        text
    })
}
