//! Fixed, read-only routes. There is no file server or request-selected path.
use super::{Result, Workspace, html, watch::Watch};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::time::Duration;

pub(super) fn serve(workspace: &Workspace, port: u16) -> Result<()> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    let host = listener.local_addr()?.to_string();
    let watch = Watch::start(workspace);
    println!("http://{host}/");
    io::stdout().flush()?;
    eprintln!("agent-spec · Ctrl+C to stop");
    std::thread::scope(|scope| {
        // A browser can open speculative connections without sending a request.
        for _ in 0..4 {
            scope.spawn(|| {
                while let Ok((mut stream, _)) = listener.accept() {
                    let _ = respond(&mut stream, &host, workspace, &watch);
                }
            });
        }
    });
    Ok(())
}

fn reply(out: &mut TcpStream, status: &str, mime: &str, body: &str) -> io::Result<()> {
    write!(
        out,
        "HTTP/1.1 {status}\r\nContent-Type: {mime}; charset=utf-8\r\n\
        Content-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\
        Referrer-Policy: no-referrer\r\nX-Content-Type-Options: nosniff\r\n\
        Content-Security-Policy: frame-ancestors 'none'\r\n\
        Cross-Origin-Resource-Policy: same-origin\r\n\r\n",
        body.len()
    )?;
    out.write_all(body.as_bytes())
}

fn respond(stream: &mut TcpStream, host: &str, workspace: &Workspace, watch: &Watch) -> Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut input = BufReader::new((&*stream).take(16 * 1024)).lines();
    let request = input.next().ok_or("empty request")??;
    let origin = format!("http://{host}");
    let mut seen_host = false;
    loop {
        let line = input.next().ok_or("incomplete headers")??;
        if line.is_empty() {
            break;
        }
        let (name, value) = line.split_once(':').ok_or("invalid header")?;
        let value = value.trim();
        match name.to_ascii_lowercase().as_str() {
            "host" if !seen_host && value == host => seen_host = true,
            "origin" if value == origin => {}
            "host" | "origin" => return Ok(reply(stream, "403 Forbidden", "text/plain", "")?),
            _ => {}
        }
    }
    if !seen_host {
        return Ok(reply(stream, "403 Forbidden", "text/plain", "")?);
    }
    let (mime, body) = match request.as_str() {
        "GET /events HTTP/1.1" => return watch.subscribe(stream),
        "GET / HTTP/1.1" => ("text/html", html(&workspace.read(), true)?),
        "GET /data.json HTTP/1.1" => (
            "application/json",
            serde_json::to_string(&workspace.read())?,
        ),
        _ => return Ok(reply(stream, "404 Not Found", "text/plain", "")?),
    };
    Ok(reply(stream, "200 OK", mime, &body)?)
}
