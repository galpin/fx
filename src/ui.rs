use crate::{Ctx, out};
use anyhow::{Result, anyhow};
use rust_embed::RustEmbed;
use std::time::Duration;
use tiny_http::{Header, Request, Response, Server};

#[derive(RustEmbed)]
#[folder = "ui/dist/"]
struct Assets;

pub fn serve(ctx: &Ctx, port: u16, no_open: bool) -> Result<()> {
    let server = Server::http(("127.0.0.1", port))
        .map_err(|e| anyhow!("cannot listen on port {port}: {e}; try another with --port"))?;
    let port = server.server_addr().to_ip().map_or(port, |a| a.port());
    let token = token()?;
    let url = format!("http://127.0.0.1:{port}/?t={token}");
    println!("{url}");
    if !no_open && let Err(e) = open::that(&url) {
        out::failed(&format!(
            "could not open a browser: {e}; open the address yourself"
        ));
    }
    while !out::interrupted() {
        if let Some(request) = server.recv_timeout(Duration::from_millis(200))? {
            respond(ctx, request, &token);
        }
    }
    Ok(())
}

fn token() -> Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

fn respond(ctx: &Ctx, request: Request, token: &str) {
    let (path, query) = request.url().split_once('?').unwrap_or((request.url(), ""));
    let in_query = query.split('&').any(|p| p == format!("t={token}"));
    let in_header = request
        .headers()
        .iter()
        .any(|h| h.field.equiv("X-Fx-Token") && h.value == token);
    let response = match path {
        "/" if !in_query => status(401),
        "/" => file("index.html"),
        p if p.starts_with("/assets/") => file(&p[1..]),
        p if p.starts_with("/api/") && !in_query && !in_header => status(401),
        "/api/project" => json(&serde_json::json!({ "repo": ctx.project.repo })),
        _ => status(404),
    };
    // The client may have gone away; nothing to do about it.
    let _ = request.respond(response);
}

type Reply = Response<std::io::Cursor<Vec<u8>>>;

fn status(code: u16) -> Reply {
    Response::from_data(Vec::new()).with_status_code(code)
}

fn json(value: &impl serde::Serialize) -> Reply {
    let body = serde_json::to_vec(value).expect("a value that serialises");
    Response::from_data(body).with_header(
        Header::from_bytes("Content-Type", "application/json").expect("a valid header"),
    )
}

fn file(path: &str) -> Reply {
    let Some(asset) = Assets::get(path) else {
        return status(404);
    };
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    Response::from_data(asset.data.into_owned())
        .with_header(Header::from_bytes("Content-Type", mime.as_ref()).expect("a valid header"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_hex_and_differ() {
        let (a, b) = (token().unwrap(), token().unwrap());
        assert_eq!(a.len(), 32);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }
}
