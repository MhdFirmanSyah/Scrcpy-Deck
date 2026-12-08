#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};

struct Proc(Mutex<Option<Child>>);

const OS_DIR: &str = if cfg!(windows) { "windows" } else { "linux" };

fn exe(name: &str) -> String {
    if cfg!(windows) { format!("{name}.exe") } else { name.to_string() }
}

/// Windows: ekstrak zip scrcpy yang tertanam di exe ke %LOCALAPPDATA%\\ScrcpyDeck (sekali saja).
#[cfg(all(windows, has_pack))]
fn embedded_dir() -> Option<PathBuf> {
    use std::io::Cursor;
    static PACK: &[u8] = include_bytes!("../bin/windows/scrcpy-pack.zip");
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
        .join("ScrcpyDeck")
        .join(format!("bin-{}", PACK.len()));
    if base.join("scrcpy.exe").exists() {
        return Some(base);
    }
    let mut ar = zip::ZipArchive::new(Cursor::new(PACK)).ok()?;
    // Zip resmi punya satu folder teratas (scrcpy-win64-vX/); buang kalau ada.
    let strip = (0..ar.len()).all(|i| match ar.by_index(i) {
        Ok(f) => f.is_dir() || f.enclosed_name().map_or(true, |n| n.components().count() > 1),
        Err(_) => true,
    });
    for i in 0..ar.len() {
        let mut f = ar.by_index(i).ok()?;
        let Some(name) = f.enclosed_name() else { continue };
        let rel: PathBuf = name.components().skip(if strip { 1 } else { 0 }).collect();
        if rel.as_os_str().is_empty() { continue; }
        let out = base.join(rel);
        if f.is_dir() {
            std::fs::create_dir_all(&out).ok()?;
        } else {
            if let Some(p) = out.parent() { std::fs::create_dir_all(p).ok()?; }
            let mut o = std::fs::File::create(&out).ok()?;
            std::io::copy(&mut f, &mut o).ok()?;
        }
    }
    if base.join("scrcpy.exe").exists() { Some(base) } else { None }
}

#[cfg(not(all(windows, has_pack)))]
fn embedded_dir() -> Option<PathBuf> { None }

/// Cari folder berisi scrcpy: resource bundle, bin/<os> di samping exe, dan (Windows) folder exe itu sendiri.
fn bundled_dir(app: &AppHandle) -> Option<PathBuf> {
    if let Some(d) = embedded_dir() {
        return Some(d);
    }
    let mut c: Vec<PathBuf> = Vec::new();
    if let Ok(r) = app.path().resource_dir() {
        c.push(r.join("bin").join(OS_DIR));
    }
    if let Some(x) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
        c.push(x.join("bin").join(OS_DIR));
        if cfg!(windows) {
            c.push(x.join("bin"));
            c.push(x);
        }
    }
    c.into_iter().find(|d| d.join(exe("scrcpy")).exists())
}

#[cfg(unix)]
fn make_exec(p: &PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(m) = std::fs::metadata(p) {
        let mut perm = m.permissions();
        perm.set_mode(0o755);
        let _ = std::fs::set_permissions(p, perm);
    }
}

/// Bangun Command untuk "scrcpy" atau "adb": pakai binary bundle kalau ada, kalau tidak pakai PATH.
fn cmd(app: &AppHandle, name: &str) -> Command {
    let mut c;
    match bundled_dir(app) {
        Some(d) => {
            let p = d.join(exe(name));
            #[cfg(unix)]
            { make_exec(&p); make_exec(&d.join(exe("adb"))); }
            c = Command::new(&p);
            let adb = d.join(exe("adb"));
            if adb.exists() { c.env("ADB", adb); }
            let server = d.join("scrcpy-server");
            if server.exists() { c.env("SCRCPY_SERVER_PATH", server); }
            c.env("SCRCPY_ICON_DIR", &d);
        }
        None => c = Command::new(exe(name)),
    }
    // AppImage menyetel LD_LIBRARY_PATH ke library miliknya; jangan diwariskan ke scrcpy/adb.
    if std::env::var_os("APPIMAGE").is_some() {
        c.env_remove("LD_LIBRARY_PATH");
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

fn run_once(app: &AppHandle, name: &str, args: Vec<String>) -> Result<String, String> {
    let out = cmd(app, name)
        .args(args)
        .output()
        .map_err(|e| format!("Gagal menjalankan {name}: {e}. Pastikan binary ada di PATH atau di src-tauri/bin/{OS_DIR}/"))?;
    let mut s = String::from_utf8_lossy(&out.stdout).to_string();
    s.push_str(&String::from_utf8_lossy(&out.stderr));
    Ok(s)
}

#[tauri::command]
fn adb_run(app: AppHandle, args: Vec<String>) -> Result<String, String> {
    const ALLOWED: [&str; 6] = ["devices", "connect", "disconnect", "pair", "tcpip", "kill-server"];
    match args.first() {
        Some(a) if ALLOWED.contains(&a.as_str()) => run_once(&app, "adb", args),
        _ => Err("Perintah adb tidak diizinkan dari UI".into()),
    }
}

#[tauri::command]
fn scrcpy_run_once(app: AppHandle, args: Vec<String>) -> Result<String, String> {
    if !args.iter().any(|a| a.starts_with("--list-")) {
        return Err("Hanya perintah --list-* yang diizinkan".into());
    }
    run_once(&app, "scrcpy", args)
}

fn pipe<R: Read + Send + 'static>(app: AppHandle, r: R) {
    std::thread::spawn(move || {
        for line in BufReader::new(r).lines().map_while(Result::ok) {
            let _ = app.emit("scrcpy-log", line);
        }
    });
}

#[tauri::command]
fn scrcpy_start(app: AppHandle, state: State<Proc>, args: Vec<String>) -> Result<(), String> {
    let mut guard = state.0.lock().unwrap();
    if let Some(c) = guard.as_mut() {
        if c.try_wait().map_err(|e| e.to_string())?.is_none() {
            return Err("scrcpy sudah berjalan. Klik Stop dulu.".into());
        }
    }
    let mut child = cmd(&app, "scrcpy")
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Gagal menjalankan scrcpy: {e}"))?;
    if let Some(o) = child.stdout.take() { pipe(app.clone(), o); }
    if let Some(e) = child.stderr.take() { pipe(app.clone(), e); }
    *guard = Some(child);
    Ok(())
}

#[tauri::command]
fn scrcpy_stop(state: State<Proc>) -> Result<(), String> {
    if let Some(mut c) = state.0.lock().unwrap().take() {
        let _ = c.kill();
        let _ = c.wait();
    }
    Ok(())
}

fn main() {
    let _ = embedded_dir(); // ekstrak lebih awal di Windows (no-op di Linux)
    tauri::Builder::default()
        .manage(Proc(Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![adb_run, scrcpy_run_once, scrcpy_start, scrcpy_stop])
        .on_window_event(|w, e| {
            if let tauri::WindowEvent::CloseRequested { .. } = e {
                if let Some(s) = w.try_state::<Proc>() {
                    if let Some(mut c) = s.0.lock().unwrap().take() { let _ = c.kill(); }
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("gagal menjalankan Scrcpy Deck");
}
