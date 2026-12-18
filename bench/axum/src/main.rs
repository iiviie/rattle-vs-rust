//! The same routes as ../programs/server.rs, written as Rust services usually are: axum, tokio and serde.
//! Rattle has no such libraries, so this shows what its absence of an ecosystem costs.
use axum::{Router, extract::{Path, State}, http::StatusCode, response::Html, routing::get};
use serde::Serialize;
use std::{collections::HashMap, sync::{Arc, Mutex}};

#[path = "../../programs/page.rs"]
mod page;

struct Shared { users: Vec<page::User>, visits: Mutex<HashMap<u64, u64>> }

#[derive(Serialize)]
struct Reply<'a> { id: u64, name: &'a str, email: &'a str, score: u64, visits: u64, active: bool }

fn reply(user: &page::User, visits: u64) -> Reply<'_> {
    Reply { id: user.id, name: &user.name, email: &user.email, score: user.score, visits, active: user.active }
}

type App = State<Arc<Shared>>;
type Text = ([(axum::http::HeaderName, &'static str); 1], String);

fn json<T: Serialize>(value: &T) -> Text {
    ([(axum::http::header::CONTENT_TYPE, "application/json")], serde_json::to_string(value).unwrap())
}

#[tokio::main]
async fn main() {
    let address = std::env::args().nth(1).unwrap();
    let shared = Arc::new(Shared { users: page::users(10_000), visits: Mutex::new(HashMap::new()) });
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/json", get(|State(shared): App| async move {
            json(&shared.users[..50].iter().map(|user| reply(user, 0)).collect::<Vec<_>>())
        }))
        .route("/page", get(|State(shared): App| async move { Html(page::page("Users & scores", &shared.users[..200])) }))
        .route("/users/{id}", get(|State(shared): App, Path(id): Path<usize>| async move {
            let Some(user) = shared.users.get(id) else { return Err(StatusCode::NOT_FOUND); };
            let visits = { let mut visits = shared.visits.lock().unwrap(); let count = visits.entry(user.id).or_insert(0); *count += 1; *count };
            Ok(json(&reply(user, visits)))
        }))
        .with_state(shared);
    let listener = tokio::net::TcpListener::bind(address).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
