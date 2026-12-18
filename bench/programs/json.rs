//! A handwritten JSON parser and printer over an enum with owned data.
mod harness;

enum Json { Null, Bool(bool), Number(i64), Text(String), List(Vec<Json>), Object(Vec<(String, Json)>) }

struct Parser<'a> { bytes: &'a [u8], at: usize }

impl<'a> Parser<'a> {
    fn space(&mut self) {
        while self.at < self.bytes.len() && (self.bytes[self.at] == b' ' || self.bytes[self.at] == b'\n') { self.at += 1; }
    }

    fn peek(&mut self) -> u8 {
        self.space();
        if self.at < self.bytes.len() { self.bytes[self.at] } else { 0 }
    }

    fn text(&mut self) -> Option<String> {
        self.at += 1;
        let mut out = String::new();
        while self.at < self.bytes.len() {
            let mut byte = self.bytes[self.at];
            self.at += 1;
            if byte == b'"' { return Some(out); }
            if byte == b'\\' {
                byte = match self.bytes[self.at] { b'n' => b'\n', b't' => b'\t', other => other };
                self.at += 1;
            }
            out.push(byte as char);
        }
        None
    }

    fn word(&mut self, word: &[u8], value: Json) -> Option<Json> {
        if self.at + word.len() > self.bytes.len() { return None; }
        for i in 0..word.len() { if self.bytes[self.at + i] != word[i] { return None; } }
        self.at += word.len();
        Some(value)
    }

    fn value(&mut self) -> Option<Json> {
        match self.peek() {
            b'{' => {
                self.at += 1;
                let mut fields = Vec::new();
                if self.peek() == b'}' { self.at += 1; return Some(Json::Object(fields)); }
                loop {
                    if self.peek() != b'"' { return None; }
                    let key = self.text()?;
                    if self.peek() != b':' { return None; }
                    self.at += 1;
                    let value = self.value()?;
                    fields.push((key, value));
                    let next = self.peek();
                    self.at += 1;
                    if next == b'}' { return Some(Json::Object(fields)); }
                    if next != b',' { return None; }
                }
            }
            b'[' => {
                self.at += 1;
                let mut items = Vec::new();
                if self.peek() == b']' { self.at += 1; return Some(Json::List(items)); }
                loop {
                    let value = self.value()?;
                    items.push(value);
                    let next = self.peek();
                    self.at += 1;
                    if next == b']' { return Some(Json::List(items)); }
                    if next != b',' { return None; }
                }
            }
            b'"' => Some(Json::Text(self.text()?)),
            b't' => self.word(b"true", Json::Bool(true)),
            b'f' => self.word(b"false", Json::Bool(false)),
            b'n' => self.word(b"null", Json::Null),
            _ => {
                let negative = self.bytes[self.at] == b'-';
                if negative { self.at += 1; }
                let (start, mut number) = (self.at, 0i64);
                while self.at < self.bytes.len() && self.bytes[self.at] >= b'0' && self.bytes[self.at] <= b'9' {
                    number = number * 10 + (self.bytes[self.at] - b'0') as i64;
                    self.at += 1;
                }
                if self.at == start { return None; }
                Some(Json::Number(if negative { -number } else { number }))
            }
        }
    }
}

fn quote(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
}

fn print(value: &Json, out: &mut String) {
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(true) => out.push_str("true"),
        Json::Bool(false) => out.push_str("false"),
        Json::Number(number) => out.push_str(&number.to_string()),
        Json::Text(text) => quote(text, out),
        Json::List(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 { out.push(','); }
                print(item, out);
            }
            out.push(']');
        }
        Json::Object(fields) => {
            out.push('{');
            for (i, (key, item)) in fields.iter().enumerate() {
                if i > 0 { out.push(','); }
                quote(key, out);
                out.push(':');
                print(item, out);
            }
            out.push('}');
        }
    }
}

fn main() {
    let mut source = String::from("[");
    for i in 0..20_000 {
        if i > 0 { source.push(','); }
        source.push_str(&format!("{{\"id\": {}, \"name\": \"user \\\"{}\\\"\", \"tags\": [\"a\", \"bc\", null], \"score\": -{}, \"active\": {}}}", i, i, i * 37 % 1000, i % 3 == 0));
    }
    source.push(']');
    harness::run("json", || {
        let mut parser = Parser { bytes: source.as_bytes(), at: 0 };
        let value = parser.value().unwrap();
        let mut out = String::new();
        print(&value, &mut out);
        let mut sum = out.len() as u64;
        for &byte in out.as_bytes().iter().step_by(97) { sum = harness::mix(sum, byte as u64); }
        sum
    });
}
