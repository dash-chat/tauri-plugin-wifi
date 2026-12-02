const COMMANDS: &[&str] = &[
  "network",
  "subscribe_to_network",
  "added_ssids",
  "add",
  "request_join",
  "forget",
];

fn main() {
  tauri_plugin::Builder::new(COMMANDS)
    .android_path("android")
    .ios_path("ios")
    .build();
}
