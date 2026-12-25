use ldtray::{Event, Icon, Tray, TrayConfig};
use std::{
    env,
    ffi::OsStr,
    fs::{self, File, OpenOptions},
    io::{Cursor, Read, Write},
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
    process::Command,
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
            let mut req = server.recv().unwrap();
            let res = respond(&mut req)
                .with_header(Header::from_bytes("Cache-Control", "no-cache").unwrap());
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

fn respond(req: &mut Request) -> Response<Cursor<Vec<u8>>> {
    let home = env::home_dir().unwrap();
    let vault = home.join("zip");
    let repos = home.join("repos");

    if fs::exists(&vault).is_ok_and(|v| !v) {
        fs::create_dir(&vault).unwrap();
    }

    let method = req.method();
    let url = req.url();
    let (path, params) = match url.split_once("?") {
        Some((path, params)) => (path, params),
        None => (url, ""),
    };

    match (method, path) {
        (Method::Get, "/") => {
            let mut res = Response::from_string(include_str!("index.html"));
            res.add_header(Header::from_bytes("Content-Type", "text/html").unwrap());
            res
        }
        (Method::Get, "/next") => {
            let notes = sorted_note_names(&vault);

            let current = match notes.iter().enumerate().find(|(_, name)| *name == params) {
                Some((idx, _)) => idx as i64,
                None => -1,
            };
            let default = "done!".to_string();
            let note = notes.get((current + 1) as usize).unwrap_or(&default);
            let body = fs::read_to_string(vault.join(&note)).unwrap_or_default();
            Response::from_string(format!("{note}\n{body}"))
        }
        (Method::Get, "/prev") => {
            let notes = sorted_note_names(&vault);

            let current = match notes
                .iter()
                .enumerate()
                .rev()
                .find(|(_, name)| *name == params)
            {
                Some((idx, _)) => idx,
                None => notes.len(),
            };
            let default = "done!".to_string();
            let note = if current > 0 {
                notes.get(current - 1).unwrap_or(&default)
            } else {
                &default
            };
            let body = fs::read_to_string(vault.join(&note)).unwrap_or_default();
            Response::from_string(format!("{note}\n{body}"))
        }
        (Method::Post, "/git") => {
            let Some((repo, file)) = params.split_once("=") else {
                return Response::from_string("ERR").with_status_code(400);
            };
            let repo = repo.to_string();
            let file_src = file.to_string();
            let file = file
                .to_string()
                .replace(&repo, "")
                .replace("-", " ")
                .replace("  ", "")
                .replace(" .", ".")
                .trim()
                .replace(" ", "-");

            let mut message = String::new();
            let _ = req.as_reader().read_to_string(&mut message);

            let contents = fs::read_to_string(vault.join(&file_src)).unwrap_or_default();
            let _ = fs::write(repos.join(&repo).join(&file), contents);

            let out = Command::new("git")
                .current_dir(repos.join(&repo))
                .arg("add")
                .arg(&file)
                .output();
            println!("{} git add code {}", &repo, out.unwrap().status);

            let out = Command::new("git")
                .current_dir(repos.join(&repo))
                .arg("commit")
                .arg("-m")
                .arg(&message)
                .output();
            println!("{} git commit code {}", &repo, out.unwrap().status);

            let out = Command::new("git")
                .current_dir(repos.join(&repo))
                .arg("push")
                .output();
            println!("{} git push code {}", &repo, out.unwrap().status);

            Response::from_string("GIT OK")
        }
        (Method::Get, path) => {
            let path = Path::new(&vault).join(&path[1..]);
            match File::open(&path) {
                Ok(mut file) => {
                    let mut buf = Vec::new();
                    file.read_to_end(&mut buf).unwrap();
                    Response::from_data(buf).with_header(
                        Header::from_bytes("Content-Type", get_content_type(&path)).unwrap(),
                    )
                }
                Err(e) => Response::from_string(e.to_string()).with_status_code(404),
            }
        }
        (Method::Put, path) => {
            let path = Path::new(&vault).join(&path[1..]);
            let mut buf = Vec::new();
            let _ = req.as_reader().read_to_end(&mut buf);
            fs::write(path, buf).unwrap();
            Response::from_string("OK")
        }
        (Method::Post, path) => {
            let path = Path::new(&vault).join(&path[1..]);
            let mut added = String::new();
            let _ = req.as_reader().read_to_string(&mut added);
            if fs::exists(&path).is_ok_and(|v| !v) {
                let _ = File::create_new(&path);
            }

            let mut lines: Vec<_> = fs::read_to_string(&path)
                .unwrap_or_default()
                .lines()
                .map(|l| l.to_string())
                .collect();
            let len = lines.len();
            match lines.get_mut(len - 2) {
                Some(line) => line.push_str(&added),
                None => (),
            }
            lines.pop();

            let _ = fs::write(&path, lines.join("\n"));
            Response::from_string("OK")
        }
        _ => Response::from_string("Unsupported operation").with_status_code(400),
    }
}

fn get_content_type(path: &Path) -> &'static str {
    let extension = match path.extension() {
        None => return "text/plain",
        Some(e) => e,
    };

    match extension.to_str().unwrap() {
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "html" => "text/html",
        _ => "text/plain; charset=utf8",
    }
}

fn sorted_note_names(vault: &Path) -> Vec<String> {
    let now = chrono::Local::now()
        .checked_add_days(chrono::Days::new(1))
        .unwrap()
        .to_rfc3339();
    let (now, _time) = now.split_once("T").unwrap();
    let now = now.to_string();

    let notes: Vec<_> = fs::read_dir(vault)
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| !path.is_dir())
        .map(|path| (path.clone(), fs::read_to_string(path).unwrap_or_default()))
        .collect();

    let mut notes: Vec<_> = notes
        .iter()
        .map(|(path, note)| (path, note.lines().last().unwrap_or_default()))
        .filter(|(_, meta)| &meta[5..8] == "zip")
        .map(|(path, meta)| {
            let date = &meta[9..19];
            format!(
                "{}-{}",
                date,
                path.file_name()
                    .unwrap_or(OsStr::new(""))
                    .to_str()
                    .unwrap_or_default()
                    .to_string()
            )
        })
        .filter(|date| date < &now)
        .collect();

    notes.sort();
    notes.iter().map(|name| name[11..].to_string()).collect()
}
