//! HTML components that return text, as a server-rendered front end has. Used by `ssr` and `server`.

pub struct User { pub id: u64, pub name: String, pub email: String, pub score: u64, pub active: bool }

pub fn users(count: u64) -> Vec<User> {
    let mut all = Vec::new();
    for id in 0..count {
        all.push(User {
            id,
            name: format!("User <{id}> & Co"),
            email: format!("user{id}@example.com"),
            score: id * 7919 % 1000,
            active: id % 3 != 0,
        });
    }
    all
}

pub fn escape(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            other => out.push(other),
        }
    }
}

fn badge(active: bool, out: &mut String) {
    let (class, text) = if active { ("on", "Active") } else { ("off", "Idle") };
    out.push_str("<span class=\"badge ");
    out.push_str(class);
    out.push_str("\">");
    out.push_str(text);
    out.push_str("</span>");
}

fn row(user: &User, out: &mut String) {
    out.push_str("<tr id=\"u");
    out.push_str(&user.id.to_string());
    out.push_str("\"><td>");
    escape(&user.name, out);
    out.push_str("</td><td><a href=\"mailto:");
    escape(&user.email, out);
    out.push_str("\">");
    escape(&user.email, out);
    out.push_str("</a></td><td>");
    out.push_str(&user.score.to_string());
    out.push_str("</td><td>");
    badge(user.active, out);
    out.push_str("</td></tr>");
}

pub fn page(title: &str, users: &[User]) -> String {
    let mut out = String::new();
    out.push_str("<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>");
    escape(title, &mut out);
    out.push_str("</title><style>body{font:14px system-ui;margin:2rem}td{padding:4px 12px;border-bottom:1px solid #ddd}.on{color:green}.off{color:#888}</style></head><body><h1>");
    escape(title, &mut out);
    out.push_str("</h1><table><tbody>");
    for user in users.iter() { row(user, &mut out); }
    out.push_str("</tbody></table></body></html>");
    out
}
