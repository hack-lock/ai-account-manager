//! Dev-only real WebView2 Account Isolation, Persistence & Wipe Test.
//!
//! Run with:
//!   cargo run --example isolation_test
//!
//! Verifies using two REAL Tauri 2.13+ `profile_identifier` WebView2 windows against
//! a local `127.0.0.1` HTTP server:
//!   1. Account A writes a cookie and `localStorage` marker.
//!   2. Account B opens and sees NEITHER Account A's cookie NOR `localStorage`.
//!   3. Closing & reopening Account A restores Account A's cookie & `localStorage`.
//!   4. Calling `remove_profile(A)` removes A cleanly while Account B remains isolated.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tauri::{Url, WebviewUrl, WebviewWindowBuilder};
use uuid::Uuid;

#[derive(Default)]
struct Report {
    a_set: bool,
    b_isolated: Option<bool>,
    a_persisted: Option<bool>,
    wipe_ok: Option<bool>,
    b_still_present: Option<bool>,
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind local test server");
    let port = listener.local_addr().expect("addr").port();
    let report = Arc::new(Mutex::new(Report::default()));
    let report_srv = report.clone();

    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            handle_client(stream, &report_srv);
        }
    });

    let id_a = Uuid::new_v4();
    let id_b = Uuid::new_v4();
    let base_url = format!("http://127.0.0.1:{port}");
    let report_app = report.clone();

    tauri::Builder::default()
        .setup(move |app| {
            let handle = app.handle().clone();
            let base = base_url.clone();
            let rep = report_app.clone();

            tauri::async_runtime::spawn(async move {
                // Step 1: Open Profile A and set cookie + localStorage
                let url_a1 = Url::parse(&format!("{base}/set?acct=A")).expect("url");
                let win_a1 = WebviewWindowBuilder::new(&handle, "iso-a-1", WebviewUrl::External(url_a1))
                    .title("Isolation Test A1")
                    .visible(false)
                    .profile_identifier(*id_a.as_bytes())
                    .build()
                    .expect("build A1");
                wait_until(|| rep.lock().unwrap().a_set, 15).await;
                let _ = win_a1.close();
                tokio_wait_ms(800).await;

                // Step 2: Open Profile B and verify ZERO data from A
                let url_b = Url::parse(&format!("{base}/check?expect=EMPTY")).expect("url");
                let win_b = WebviewWindowBuilder::new(&handle, "iso-b", WebviewUrl::External(url_b))
                    .title("Isolation Test B")
                    .visible(false)
                    .profile_identifier(*id_b.as_bytes())
                    .build()
                    .expect("build B");
                wait_until(|| rep.lock().unwrap().b_isolated.is_some(), 15).await;
                let _ = win_b.close();
                tokio_wait_ms(800).await;

                // Step 3: Reopen Profile A (simulates hibernate/restart) and verify persistence
                let url_a2 = Url::parse(&format!("{base}/check?expect=A")).expect("url");
                let win_a2 = WebviewWindowBuilder::new(&handle, "iso-a-2", WebviewUrl::External(url_a2))
                    .title("Isolation Test A2")
                    .visible(false)
                    .profile_identifier(*id_a.as_bytes())
                    .build()
                    .expect("build A2");
                wait_until(|| rep.lock().unwrap().a_persisted.is_some(), 15).await;
                let _ = win_a2.close();
                tokio_wait_ms(1200).await;

                // Step 4: Remove Profile A and verify A is gone while B stays listed
                let mut removed = false;
                for _ in 0..8 {
                    if handle.remove_profile(*id_a.as_bytes()).await.is_ok() {
                        removed = true;
                        break;
                    }
                    tokio_wait_ms(500).await;
                }
                let remaining = handle.fetch_profile_identifiers().await.unwrap_or_default();
                let a_gone = removed && !remaining.contains(id_a.as_bytes());
                let b_kept = remaining.contains(id_b.as_bytes());
                {
                    let mut r = rep.lock().unwrap();
                    r.wipe_ok = Some(a_gone);
                    r.b_still_present = Some(b_kept);
                }

                // Best-effort cleanup of Profile B
                for _ in 0..8 {
                    if handle.remove_profile(*id_b.as_bytes()).await.is_ok() {
                        break;
                    }
                    tokio_wait_ms(400).await;
                }

                let r = rep.lock().unwrap();
                println!("ISOLATION_RESULT a_set={} b_isolated={:?} a_persisted={:?} wipe_ok={:?} b_still_present={:?}",
                    r.a_set, r.b_isolated, r.a_persisted, r.wipe_ok, r.b_still_present);

                let all_pass = r.a_set
                    && r.b_isolated == Some(true)
                    && r.a_persisted == Some(true)
                    && r.wipe_ok == Some(true)
                    && r.b_still_present == Some(true);

                handle.exit(if all_pass { 0 } else { 1 });
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("run isolation test");
}

async fn tokio_wait_ms(ms: u64) {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(ms));
        let _ = tx.send(());
    });
    while rx.try_recv().is_err() {
        std::thread::sleep(Duration::from_millis(50));
    }
}

async fn wait_until<F: Fn() -> bool>(cond: F, timeout_secs: u64) {
    let start = std::time::Instant::now();
    while !cond() && start.elapsed() < Duration::from_secs(timeout_secs) {
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn handle_client(mut stream: std::net::TcpStream, report: &Arc<Mutex<Report>>) {
    let mut buf = [0u8; 4096];
    let n = stream.read(&mut buf).unwrap_or(0);
    if n == 0 {
        return;
    }
    let req = String::from_utf8_lossy(&buf[..n]);
    let first_line = req.lines().next().unwrap_or("");
    let path = first_line.split_whitespace().nth(1).unwrap_or("/");
    let cookie_header = req
        .lines()
        .find(|l| l.to_ascii_lowercase().starts_with("cookie:"))
        .unwrap_or("")
        .to_string();

    if path.starts_with("/set?acct=A") {
        let body = r#"<!doctype html><html><body><script>
            localStorage.setItem('aam_user', 'A');
            fetch('/done-set');
        </script></body></html>"#;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nSet-Cookie: aam_session=acctA; Path=/; SameSite=Lax; Max-Age=3600\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = stream.write_all(resp.as_bytes());
    } else if path.starts_with("/done-set") {
        report.lock().unwrap().a_set = true;
        let _ = stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
    } else if path.starts_with("/check?expect=") {
        let expect = path.split("expect=").nth(1).unwrap_or("");
        let has_cookie_a = cookie_header.contains("aam_session=acctA");
        let body = format!(
            r#"<!doctype html><html><body><script>
                const ls = localStorage.getItem('aam_user') || 'NONE';
                fetch('/report?expect={expect}&cookieA={has_cookie_a}&ls=' + encodeURIComponent(ls));
            </script></body></html>"#
        );
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = stream.write_all(resp.as_bytes());
    } else if path.starts_with("/report?") {
        let mut r = report.lock().unwrap();
        if path.contains("expect=EMPTY") {
            let clean = path.contains("cookieA=false") && path.contains("ls=NONE");
            r.b_isolated = Some(clean);
        } else if path.contains("expect=A") {
            let persisted = path.contains("cookieA=true") && path.contains("ls=A");
            r.a_persisted = Some(persisted);
        }
        let _ = stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
    } else {
        let _ = stream
            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    }
}
