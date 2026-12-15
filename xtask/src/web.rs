//! `cargo xtask web NAME`: build an example for the browser and serve it, or
//! write its hostable bundle to a directory.
//!
//! Serving builds at the debug or release profile through [`bundle::page`]
//! into `web/NAME/` under cargo's target directory, and a std-only static
//! server, in this process, serves that directory until Ctrl+C. Nothing is
//! spawned that outlives xtask, and the build children run in process groups
//! it ends itself. `--out DIR` writes [`bundle::hostable`]'s bundle instead,
//! as `cargo xtask docs --web` does for the docs.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;

use anyhow::{Context, Result, bail};

use crate::bundle::{self, Artifact};
use crate::process;

pub struct Plan {
    pub example: String,
    pub mode: Mode,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    /// Build at `profile` and serve on `port`.
    Serve { profile: bundle::Profile, port: u16 },
    /// Write the hostable bundle to this directory, relative to the
    /// workspace root.
    Write(PathBuf),
}

pub fn run(plan: &Plan) -> Result<()> {
    let root = process::workspace_root();
    ensure_example_exists(&root, &plan.example)?;
    let example = Artifact::Example(&plan.example);
    let title = format!("eggshell: {}", plan.example);
    match &plan.mode {
        Mode::Serve { profile, port } => {
            let out = process::target_dir().join("web").join(&plan.example);
            bundle::page(example, *profile, &title, &out)?;
            serve(&out, *port)
        }
        Mode::Write(out) => bundle::hostable(example, &title, &root.join(out)),
    }
}

fn ensure_example_exists(root: &Path, name: &str) -> Result<()> {
    let known = crate::examples::list(&root.join("examples"))?;
    if known.iter().any(|example| example.name == name) {
        return Ok(());
    }
    let names: Vec<_> = known.iter().map(|e| e.name.as_str()).collect();
    bail!("no example `{name}`; known: {}", names.join(", "))
}

fn serve(dir: &Path, port: u16) -> Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port))
        .with_context(|| format!("binding 127.0.0.1:{port}"))?;
    let address = listener.local_addr()?;
    println!(
        "serving {} at http://{address}/  (Ctrl+C to stop)",
        dir.display()
    );
    let dir = dir.to_path_buf();
    for stream in listener.incoming().flatten() {
        let dir = dir.clone();
        thread::spawn(move || {
            let _ = respond(stream, &dir);
        });
    }
    Ok(())
}

/// Maps a request target to a file under `dir`, refusing anything that
/// leaves it.
pub fn resolve(dir: &Path, target: &str) -> Option<PathBuf> {
    let path = target.split(['?', '#']).next()?.trim_start_matches('/');
    let mut resolved = dir.to_path_buf();
    for part in path.split('/').filter(|part| !part.is_empty()) {
        if part == ".." || part.contains(['\\', '\0']) {
            return None;
        }
        resolved.push(part);
    }
    if path.is_empty() || path.ends_with('/') {
        resolved.push("index.html");
    }
    Some(resolved)
}

pub fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("css") => "text/css; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn respond(mut stream: TcpStream, dir: &Path) -> std::io::Result<()> {
    let mut request_line = String::new();
    BufReader::new(&stream).read_line(&mut request_line)?;
    let mut parts = request_line.split_whitespace();
    let (method, target) = (parts.next(), parts.next());
    let file = match (method, target) {
        (Some("GET"), Some(target)) => {
            resolve(dir, target).and_then(|p| fs::read(&p).ok().map(|b| (p, b)))
        }
        _ => None,
    };
    match file {
        Some((path, body)) => {
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
                content_type(&path),
                body.len()
            )?;
            stream.write_all(&body)
        }
        None => stream
            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"),
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use super::*;
    use crate::testing::TempDir;

    #[test]
    fn resolve_stays_inside_the_directory() {
        let dir = Path::new("/srv");
        assert_eq!(resolve(dir, "/"), Some(dir.join("index.html")));
        assert_eq!(resolve(dir, "/app.js?v=1"), Some(dir.join("app.js")));
        assert_eq!(resolve(dir, "/a/../../etc/passwd"), None);
    }

    #[test]
    fn wasm_is_served_with_its_mime_type() {
        assert_eq!(content_type(Path::new("app_bg.wasm")), "application/wasm");
        assert_eq!(
            content_type(Path::new("app.js")),
            "text/javascript; charset=utf-8"
        );
    }

    #[test]
    fn serves_files_and_refuses_unknown_ones() {
        let tmp = TempDir::new("web");
        fs::write(tmp.path().join("index.html"), "hi").unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let dir = tmp.path().to_path_buf();
        let server = thread::spawn(move || {
            for stream in listener.incoming().take(2).flatten() {
                respond(stream, &dir).unwrap();
            }
        });
        let get = |target: &str| {
            let mut stream = TcpStream::connect(address).unwrap();
            write!(stream, "GET {target} HTTP/1.1\r\n\r\n").unwrap();
            let mut reply = String::new();
            stream.read_to_string(&mut reply).unwrap();
            reply
        };
        let index = get("/");
        let missing = get("/nope.js");
        server.join().unwrap();
        assert!(index.starts_with("HTTP/1.1 200") && index.ends_with("hi"));
        assert!(missing.starts_with("HTTP/1.1 404"));
    }
}
