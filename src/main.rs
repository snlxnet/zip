use ldtray::{Event, Icon, Tray, TrayConfig};
use std::thread;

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
            println!("Open");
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
            let req = match server.recv() {
                Ok(req) => {
                    dbg!(req);
                }
                Err(e) => {
                    dbg!(e);
                }
            };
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
