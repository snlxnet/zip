use ldtray::{Event, Icon, Tray, TrayConfig};
use std::thread;
use tiny_http::{Header, Response};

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
            let mut response = Response::from_string(include_str!("index.html"));
            response.add_header(Header::from_bytes("Cache-Control", "no-cache").unwrap());
            response.add_header(Header::from_bytes("Content-Type", "text/html").unwrap());

            let _ = req.respond(response);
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
