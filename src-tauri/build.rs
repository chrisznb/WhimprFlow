fn main() {
    // tauri.conf.json holds the release version; publik.rs reports it as APP_VERSION.
    let conf = std::fs::read_to_string("tauri.conf.json").expect("read tauri.conf.json");
    let conf: serde_json::Value = serde_json::from_str(&conf).expect("parse tauri.conf.json");
    let version = conf["version"].as_str().expect("version in tauri.conf.json");
    println!("cargo:rustc-env=WHIMPR_VERSION={version}");
    tauri_build::build();
}
