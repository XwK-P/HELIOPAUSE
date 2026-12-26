//! Stands in for api.osv.dev.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use serde_json::{Value, json};

#[derive(Clone)]
pub struct Advisory {
    pub id: &'static str,
    pub library: &'static str,
    pub version: &'static str,
    /// Added to its page.
    pub more: Value,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Trouble {
    None,
    /// Every question is answered with an error.
    AllFail,
    /// Only the pages of advisories can't be had.
    PagesFail,
    /// Says nothing about any library, which is not the same as nothing known.
    SaysNothing,
    NotJson,
}

/// Our own crate in the planted `Cargo.lock`. A question about it is answered with an error, because it is nobody's
/// business what we call our crates, and a library elsewhere may have the same name.
const OURS: &str = "helio";

/// Starts a server that runs until the test ends, and gives its address.
///
/// # Panics
/// If this machine has no free port, because then nothing can be measured.
pub fn start(known: Vec<Advisory>, trouble: Trouble) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let address = listener.local_addr().expect("a listener has an address");
    thread::spawn(move || {
        // not a limit: a caller that is gone before it asks anything gets no answer
        for stream in listener.incoming().flatten() {
            // A caller that hangs up early has its own reasons, and the test sees only what it concludes.
            let _ = answer(stream, &known, trouble);
        }
    });
    format!("http://{address}")
}

fn answer(mut stream: TcpStream, known: &[Advisory], trouble: Trouble) -> std::io::Result<()> {
    let mut lines = BufReader::new(stream.try_clone()?);
    let mut first = String::new();
    lines.read_line(&mut first)?;
    let mut length = 0;
    loop {
        let mut line = String::new();
        lines.read_line(&mut line)?;
        let line = line.trim().to_ascii_lowercase();
        if line.is_empty() {
            break;
        }
        if let Some(n) = line.strip_prefix("content-length:") {
            length = n.trim().parse().map_err(std::io::Error::other)?;
        }
        if line == "expect: 100-continue" {
            stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n")?;
        }
    }
    let mut body = vec![0; length];
    lines.read_exact(&mut body)?;
    let (status, text) = reply(first.trim(), &body, known, trouble);
    write!(stream, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len())
}

fn reply(first: &str, body: &[u8], known: &[Advisory], trouble: Trouble) -> (&'static str, String) {
    const FAILED: (&str, &str) = ("500 Internal Server Error", "{\"code\":13,\"message\":\"try again later\"}");
    let words: Vec<&str> = first.split(' ').collect();
    let page = words.get(1).and_then(|path| path.strip_prefix("/v1/vulns/"));
    match (words.first().copied(), trouble) {
        (_, Trouble::AllFail) => (FAILED.0, FAILED.1.into()),
        (_, Trouble::NotJson) => ("200 OK", "<html>Welcome to the hotel network</html>".into()),
        (Some("POST"), _) if words.get(1) == Some(&"/v1/querybatch") => match batch(body, known, trouble) {
            Some(text) => ("200 OK", text),
            None => ("400 Bad Request", "{\"code\":3,\"message\":\"bad query\"}".into()),
        },
        (Some("GET"), Trouble::PagesFail) => (FAILED.0, FAILED.1.into()),
        (Some("GET"), _) => match known.iter().find(|a| Some(a.id) == page) {
            Some(advisory) => ("200 OK", details(advisory).to_string()),
            None => ("404 Not Found", "{\"code\":5,\"message\":\"no such advisory\"}".into()),
        },
        _ => ("404 Not Found", "{}".into()),
    }
}

/// None if a query is not as OSV wants it.
fn batch(body: &[u8], known: &[Advisory], trouble: Trouble) -> Option<String> {
    let asked: Value = serde_json::from_slice(body).ok()?;
    let mut results = Vec::new();
    for query in asked["queries"].as_array()? {
        let (name, version) = (query["package"]["name"].as_str()?, query["version"].as_str()?);
        if query["package"]["ecosystem"] != "crates.io" || name == OURS {
            return None;
        }
        let hits = known.iter().filter(|a| a.library == name && a.version == version);
        let hits: Vec<Value> = hits.map(|a| json!({"id": a.id, "modified": "2026-11-02T10:00:00Z"})).collect();
        results.push(if hits.is_empty() { json!({}) } else { json!({ "vulns": hits }) });
    }
    if trouble == Trouble::SaysNothing {
        results.clear();
    }
    Some(json!({ "results": results }).to_string())
}

fn details(advisory: &Advisory) -> Value {
    let mut page = json!({
        "id": advisory.id,
        "summary": "Reads past the end of its buffer",
        "modified": "2026-11-02T10:00:00Z",
        "published": "2026-11-01T10:00:00Z",
        "affected": [{
            "package": {"name": advisory.library, "ecosystem": "crates.io"},
            "ranges": [{"type": "SEMVER", "events": [{"introduced": "0.0.0-0"}]}],
            "database_specific": {"source": "https://example.org/advisories", "categories": ["memory-corruption"], "informational": null},
        }],
    });
    if let Some(kind) = advisory.more.get("informational") {
        page["affected"][0]["database_specific"]["informational"] = kind.clone();
    }
    if let Some(date) = advisory.more.get("withdrawn") {
        page["withdrawn"] = date.clone();
    }
    page
}
