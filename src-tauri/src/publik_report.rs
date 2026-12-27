//! Sends a "Report a Bug" page (`ui/src/hub/publik-report.js`) to publik.
//!
//! The call runs here and not in the page, so the install key never reaches the
//! webview. Like publik.rs it uses the system `curl`; text and key go through a
//! curl config on stdin, never argv.

use std::path::{Path, PathBuf};

use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};

use crate::publik;

#[derive(serde::Deserialize)]
pub struct Report {
    description: String,
    email: String,
    /// JPEG pictures in base64.
    screenshots: Vec<String>,
}

#[tauri::command]
pub async fn publik_report(report: Report) -> Value {
    tauri::async_runtime::spawn_blocking(move || {
        let key = publik::read_credential().and_then(|c| c["key"].as_str().map(String::from));
        send(&report, &format!("{}/api/report", publik::origin()), key.as_deref())
    })
        .await
        .map_err(|e| e.to_string())
        .and_then(|r| r)
        .unwrap_or_else(|e| {
            eprintln!("[whimpr] bug report not sent: {e}");
            json!({ "ok": false })
        })
}

fn send(report: &Report, url: &str, key: Option<&str>) -> Result<Value, String> {
    let dir = std::env::temp_dir().join(format!("whimprflow-report-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).map_err(|e| e.to_string())?;
    let result = write_pictures(&dir, &report.screenshots).and_then(|pictures| {
        publik::curl(&["-m", "60", "-K", "-", url], &config(report, key, &pictures))
    });
    let _ = std::fs::remove_dir_all(&dir);
    result.map(|(_, answer)| answer)
}

fn write_pictures(dir: &Path, screenshots: &[String]) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    for (i, picture) in screenshots.iter().take(3).enumerate() {
        let bytes = STANDARD.decode(picture).map_err(|e| e.to_string())?;
        let path = dir.join(format!("screenshot-{}.jpg", i + 1));
        std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
        paths.push(path);
    }
    Ok(paths)
}

fn config(report: &Report, key: Option<&str>, pictures: &[PathBuf]) -> String {
    let mut config = key.map(publik::key_config).unwrap_or_default();
    for (name, value) in [
        ("appSlug", publik::APP_SLUG),
        ("surface", "in_app"),
        ("appVersion", publik::APP_VERSION),
        ("platform", publik::OS),
        ("description", &report.description),
        ("email", &report.email),
    ] {
        if !value.is_empty() {
            config += &format!("form-string = \"{name}={}\"\n", quote(value));
        }
    }
    for path in pictures {
        config += &format!("form = \"screenshots=@{};type=image/jpeg\"\n", quote(&path.to_string_lossy()));
    }
    config
}

/// Text inside a quoted value of a curl config. A raw line break would end the
/// value and start a new option, so it must not survive.
fn quote(text: &str) -> String {
    text.replace('\0', "")
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\r', "\\r")
        .replace('\n', "\\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_cannot_leave_its_config_line() {
        let report = Report {
            description: "a \"quoted\" \\ line\r\nurl = \"https://example.com\"".into(),
            email: String::new(),
            screenshots: Vec::new(),
        };
        let config = config(&report, Some("pk_test"), &[]);
        assert_eq!(config.lines().count(), 6, "{config}");
        assert!(config.lines().all(|l| l.starts_with("header = ") || l.starts_with("form-string = ")));
        assert!(config.contains(r#"description=a \"quoted\" \\ line\r\nurl = \"https://example.com\"""#));
        assert!(!config.contains("email="));
    }

    #[test]
    fn a_key_cannot_leave_its_config_line() {
        assert_eq!(publik::key_config("pk_aZ09-_."), "header = \"Authorization: Bearer pk_aZ09-_.\"\n");
        for bad in ["", "sk_other", "pk_a\"\noutput = \"/tmp/x", "pk_a\nurl = x", "pk_a\r", "pk_a\\", "pk_a b", "pk_\0", "pk_\u{e4}"] {
            assert_eq!(publik::key_config(bad), "", "{bad:?}");
        }
    }

    /// Against a server on this computer, never the real one: a report goes to people.
    #[test]
    fn a_report_arrives_with_text_picture_and_key() {
        use std::io::{Read, Write};
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/api/report", server.local_addr().unwrap());
        let seen = std::thread::spawn(move || {
            let (mut socket, _) = server.accept().unwrap();
            socket.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
            let (mut request, mut chunk) = (Vec::new(), [0u8; 4096]);
            // The last part ends with "--boundary--".
            while !request.ends_with(b"--\r\n") {
                let n = socket.read(&mut chunk).unwrap();
                assert!(n > 0, "request ended early");
                request.extend_from_slice(&chunk[..n]);
            }
            let body = r#"{"ok":true,"statusPath":"/reports/test"}"#;
            write!(socket, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
            String::from_utf8_lossy(&request).into_owned()
        });
        let report = Report {
            description: "Zeile eins\r\nmit \"Anführung\" und \\".into(),
            email: "a@example.com".into(),
            screenshots: vec![STANDARD.encode("JPEGBYTES")],
        };
        let answer = send(&report, &url, Some("pk_test")).unwrap();
        assert_eq!(answer["statusPath"], "/reports/test");
        let request = seen.join().unwrap();
        for part in [
            "Authorization: Bearer pk_test",
            "name=\"appSlug\"\r\n\r\nwimprflow\r\n",
            "name=\"surface\"\r\n\r\nin_app\r\n",
            "name=\"description\"\r\n\r\nZeile eins\r\nmit \"Anführung\" und \\\r\n",
            "name=\"email\"\r\n\r\na@example.com\r\n",
            "name=\"screenshots\"; filename=\"screenshot-1.jpg\"\r\nContent-Type: image/jpeg\r\n\r\nJPEGBYTES\r\n",
        ] {
            assert!(request.contains(part), "missing {part:?} in {request}");
        }
    }
}
