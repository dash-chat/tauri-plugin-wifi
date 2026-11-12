const COMMANDS: &[&str] = &["current", "added_ssids", "add", "request_join", "forget"];

fn main() {
  tauri_plugin::Builder::new(COMMANDS)
    .android_path("android")
    .ios_path("ios")
    .build();
}
