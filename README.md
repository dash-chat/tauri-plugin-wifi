# Tauri Plugin: Wi-Fi

A Tauri plugin for the Wi-Fi networks a mobile app configured itself: add,
join, forget and list them, and read the network the device is on. Built for
test harnesses that need to walk a phone across networks.

The model is the one iOS imposes: the app owns the networks it configured and
nothing else. It does not scan, and it cannot turn the radio off or on.

## Platform Support

| Platform | Support |
|----------|---------|
| Android  | add / forget / addedSsids / network (network suggestions, API 29+); no requestJoin |
| iOS      | add / requestJoin / forget / addedSsids / network (`NEHotspotConfiguration`) |
| Desktop  | network only, without the SSID (every other command rejects) |

## Installation

```toml
[dependencies]
tauri-plugin-wifi = { git = "https://github.com/dash-chat/tauri-plugin-wifi" }
```

```json
"tauri-plugin-wifi-api": "github:dash-chat/tauri-plugin-wifi"
```

Register the plugin:

```rust
fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_wifi::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

and grant the `wifi:default` permission in a capability.

## Usage

```ts
import { add, addedSsids, forget, network, requestJoin } from 'tauri-plugin-wifi-api'
```

- `add(ssid, passphrase)` registers a network as the app's (an empty
  `passphrase` means an open network); the platform joins it when it sees fit.
- `requestJoin(ssid, passphrase)` (iOS only) adds one, has the user asked, and
  resolves once the device is on it with an address or rejects with why not.
- `forget(ssid)` drops one and the OS falls back to whatever the user has
  saved.
- `addedSsids()` lists the app's own, in range or not.
- `network()` reads the interface: `{ ssid, address, prefixLength }`, where
  `address` is the IPv4 of the Wi-Fi interface ("" while there is none),
  `prefixLength` its subnet's (0 while there is none), and `ssid` is only
  known where the OS lets the app see it.
- The `plugin:wifi|subscribe_to_network` command streams that same reading,
  now and on every change. It is a
  [tauri-plugin-subscriptions](https://github.com/dash-chat/tauri-plugin-subscriptions)
  subscription: `subscribe<WifiNetwork>('plugin:wifi|subscribe_to_network')`.
  From Rust, `app.state::<Wifi<R>>().watch_network()` gives the same as a
  `tokio::sync::watch::Receiver`.

## Platform notes

- **iOS** needs the `com.apple.developer.networking.HotspotConfiguration` and
  `com.apple.developer.networking.wifi-info` entitlements on the host app (both
  self-serve; automatic signing adds them to the App ID). Every join shows a
  system "join this network?" alert. `ssid` is "" for networks the app did not
  configure unless the app also holds location permission.
- **Android** uses `WifiNetworkSuggestion`, so there is no `requestJoin`: a
  suggestion is joined when the platform picks it as the best candidate, and a
  network the user saved outranks it while in range. The user has to approve
  the app's suggestions once (`adb shell cmd wifi network-suggestions-set-user-approved <package>
  yes` does it from a harness). `addedSsids` needs API 30. `ssid` is ""
  without location permission. The `ACCESS_WIFI_STATE` and `CHANGE_WIFI_STATE`
  permissions are declared in the plugin's manifest and merged into the host
  app.
