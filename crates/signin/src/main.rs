//! `workshop-signin start|stop|status|export`
//! Listens on loopback only. A non-loopback address is refused before the socket opens.

use std::env;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::ExitCode;
use workshop_signin::{serve, Clock, Error};

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

async fn run() -> Result<(), Error> {
    let mut args = env::args().skip(1);
    let cmd = args.next().ok_or_else(|| Error::Bad("usage: workshop-signin start|stop|status|export".into()))?;
    let mut db = PathBuf::from("clock.sqlite");
    let mut wf_run = PathBuf::from(".");
    let mut listen = String::from("127.0.0.1:7427");
    let mut page = String::new();
    let mut pass = String::new();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--db" => db = PathBuf::from(need(&mut args, "--db")?),
            "--wf-run" => wf_run = PathBuf::from(need(&mut args, "--wf-run")?),
            "--listen" => listen = need(&mut args, "--listen")?,
            "--page" => page = need(&mut args, "--page")?,
            "--pass" => pass = need(&mut args, "--pass")?,
            other => return Err(Error::Bad(format!("unknown argument {other}"))),
        }
    }
    match cmd.as_str() {
        "start" => {
            let clock = Clock::open(&db, &wf_run)?;
            serve(clock, &listen).await
        }
        "stop" => client(&listen, "POST", "/v1/service-stop", None).map(|_| ()),
        "status" => {
            let body = client(&listen, "GET", "/status", None)?;
            print!("{body}");
            Ok(())
        }
        "export" => {
            if page.is_empty() || pass.is_empty() {
                return Err(Error::Bad("export needs --page and --pass".into()));
            }
            let path = format!("/export?page={page}&pass={pass}");
            let body = client(&listen, "GET", &path, None)?;
            print!("{body}");
            Ok(())
        }
        other => Err(Error::Bad(format!("unknown command {other}"))),
    }
}

fn need(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, Error> {
    args.next().ok_or_else(|| Error::Bad(format!("{flag} needs a value")))
}

fn client(listen: &str, method: &str, path: &str, body: Option<&str>) -> Result<String, Error> {
    workshop_signin::require_loopback(listen)?;
    let mut stream = TcpStream::connect(listen).map_err(|e| Error::Io(format!("cannot reach {listen}: {e}")))?;
    let body = body.unwrap_or("");
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {listen}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(req.as_bytes()).map_err(|e| Error::Io(e.to_string()))?;
    let mut buf = String::new();
    stream.read_to_string(&mut buf).map_err(|e| Error::Io(e.to_string()))?;
    let Some((_, rest)) = buf.split_once("\r\n\r\n") else {
        return Err(Error::Io("short response".into()));
    };
    if !buf.starts_with("HTTP/1.1 200") && !buf.starts_with("HTTP/1.0 200") {
        return Err(Error::Io(format!("service response was not 200: {}", buf.lines().next().unwrap_or(""))));
    }
    Ok(rest.to_string())
}
