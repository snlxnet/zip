use ldtray::{Event, Icon, Tray, TrayConfig};

// Temporary, taken from the examples
fn icon() -> Icon {
    let side = 16u32;
    let mut rgba = Vec::with_capacity((side * side * 4) as usize);
    for _ in 0..side * side {
        rgba.extend_from_slice(&[10, 120, 220, 255]);
    }
    Icon::from_rgba(side, side, rgba).expect("valid icon")
}

fn main() {
    let tray = match Tray::new(TrayConfig::new(icon()).tooltip("zabeleži i ponovi")) {
        Ok(tray) => tray,
        Err(err) => {
            println!("No tray!");
            return;
        }
    };

    let handle = tray.handle();
    tray.run(move |event| match event {
        Event::LeftClick => {
            println!("Open");
        }
        Event::RightClick => {
            handle.quit();
        }
        _ => (),
    })
    .unwrap();
}
