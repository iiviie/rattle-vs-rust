//! An HTTP/1.1 server with only the standard library: a thread for each connection, which it keeps alive.
//!   GET /            a short text
//!   GET /json        fifty users as JSON
//!   GET /users/ID    a look-up in a shared map behind a lock, which also counts the visit
//!   GET /page        a server-rendered page with 200 rows
mod page;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

struct Shared { users: Vec<page::User>, visits: Mutex<HashMap<u64, u64>> }

fn quote(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        if c == '"' || c == '\\' { out.push('\\'); }
        out.push(c);
    }
    out.push('"');
}

fn json(user: &page::User, visits: u64, out: &mut String) {
    out.push_str("{\"id\":");
    out.push_str(&user.id.to_string());
    out.push_str(",\"name\":");
    quote(&user.name, out);
    out.push_str(",\"email\":");
    quote(&user.email, out);
    out.push_str(",\"score\":");
    out.push_str(&user.score.to_string());
    out.push_str(",\"visits\":");
    out.push_str(&visits.to_string());
    out.push_str(if user.active { ",\"active\":true}" } else { ",\"active\":false}" });
}

fn answer(shared: &Shared, path: &str) -> (&'static str, &'static str, String) {
    if path == "/" { return ("200 OK", "text/plain", String::from("Hello, World!")); }
    if path == "/json" {
        let mut out = String::from("[");
        for i in 0..50 {
            if i > 0 { out.push(','); }
            json(&shared.users[i], 0, &mut out);
        }
        out.push(']');
        return ("200 OK", "application/json", out);
    }
    if path == "/page" { return ("200 OK", "text/html", page::page("Users & scores", &shared.users[0..200])); }
    if let Some(rest) = path.strip_prefix("/users/") {
        if let Ok(id) = rest.parse::<u64>() {
            if id < shared.users.len() as u64 {
                let visits = {
                    let mut visits = shared.visits.lock().unwrap();
                    let count = visits.entry(id).or_insert(0);
                    *count += 1;
                    *count
                };
                let mut out = String::new();
                json(&shared.users[id as usize], visits, &mut out);
                return ("200 OK", "application/json", out);
            }
        }
    }
    ("404 Not Found", "text/plain", String::from("not found"))
}

fn head_end(bytes: &[u8]) -> Option<usize> {
    let mut i = 3;
    while i < bytes.len() {
        if bytes[i] == b'\n' && bytes[i - 1] == b'\r' && bytes[i - 2] == b'\n' && bytes[i - 3] == b'\r' { return Some(i + 1); }
        i += 1;
    }
    None
}

fn path_of(head: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(head).ok()?;
    let mut words = text.split(' ');
    if words.next()? != "GET" { return None; }
    Some(words.next()?.to_string())
}

fn serve(shared: &Shared, mut stream: TcpStream) {
    if stream.set_nodelay(true).is_err() { return; }
    let mut buffer = vec![0u8; 8192];
    let mut filled = 0usize;
    loop {
        while let Some(end) = head_end(&buffer[0..filled]) {
            let Some(path) = path_of(&buffer[0..end]) else { return; };
            let (status, kind, body) = answer(shared, &path);
            let mut reply = format!("HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n\r\n", status, kind, body.len());
            reply.push_str(&body);
            if stream.write_all(reply.as_bytes()).is_err() { return; }
            let mut i = end;
            while i < filled {
                buffer[i - end] = buffer[i];
                i += 1;
            }
            filled -= end;
        }
        if filled == buffer.len() { return; }
        let size = buffer.len();
        match stream.read(&mut buffer[filled..size]) {
            Ok(0) => return,
            Ok(count) => filled += count,
            Err(_) => return,
        }
    }
}

fn main() {
    let address = std::env::args().nth(1).unwrap();
    let shared = Arc::new(Shared { users: page::users(10_000), visits: Mutex::new(HashMap::new()) });
    let listener = TcpListener::bind(address.as_str()).unwrap();
    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            let shared = shared.clone();
            thread::spawn(move || serve(&shared, stream));
        }
    }
}
