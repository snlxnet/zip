use ldtray::{Event, Icon, Tray, TrayConfig};
use std::{
    fs::File,
    io::{Cursor, Read},
    path::Path,
    thread,
};
use tiny_http::{Header, Method, Request, Response};

// Temporary, taken from the examples
fn icon() -> Icon {
    let side = 16u32;
    let mut rgba = Vec::with_capacity((side * side * 4) as usize);
    for _ in 0..side * side {
        rgba.extend_from_slice(&[10, 120, 220, 255]);
    }
    Icon::from_rgba(side, side, rgba).expect("valid icon")
}

fn try_tray() -> Result<(), ()> {
    let tray = match Tray::new(TrayConfig::new(icon()).tooltip("zabeleži i ponovi")) {
        Ok(tray) => tray,
        Err(_) => {
            return Err(());
        }
    };

    let handle = tray.handle();
    tray.run(move |event| match event {
        Event::LeftClick => {
            let _ = webbrowser::open("http://localhost:4444");
        }
        Event::RightClick => {
            handle.quit().unwrap();
        }
        _ => (),
    })
    .map_err(|_| ())
}

fn main() {
    let server = thread::spawn(|| {
        let server = tiny_http::Server::http("0.0.0.0:4444").unwrap();

        loop {
            let req = server.recv().unwrap();
            let mut res = respond(&req);
            res.add_header(Header::from_bytes("Cache-Control", "no-cache").unwrap());

            let _ = req.respond(res);
        }
    });

    match try_tray() {
        Ok(()) => (),
        Err(()) => {
            println!("No system tray, running in foreground");
            server.join().unwrap();
        }
    };
}

fn respond(req: &Request) -> Response<Cursor<Vec<u8>>> {
    let vault = "./src";

    let method = req.method();
    let url = req.url();
    let (path, params) = match url.split_once("?") {
        Some((path, params)) => (path, params.split("&")),
        None => (url, "".split("")),
    };
    println!("{path}");
    params
        .filter(|par| !par.is_empty())
        .for_each(|par| println!("> {par}"));

    match (method, path) {
        (Method::Get, "/") => {
            let mut res = Response::from_string(include_str!("index.html"));
            res.add_header(Header::from_bytes("Content-Type", "text/html").unwrap());
            res
        }
        (Method::Get, path) => {
            let path = Path::new(&vault).join(&path[1..]);
            println!("{:#?}", &path);
            match File::open(path) {
                Ok(mut file) => {
                    let mut buf = String::new();
                    let _ = file.read_to_string(&mut buf);
                    Response::from_string(buf)
                }
                Err(e) => Response::from_string(e.to_string()).with_status_code(404),
            }
        }
        _ => todo!("Direct file serving"),
    }
}
