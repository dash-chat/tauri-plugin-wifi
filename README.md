# Tauri Plugin: Wi-Fi

A Tauri plugin for the Wi-Fi networks a mobile app configured itself: add,
join, forget and list them, and read and watch the network the device is on.
Built for test harnesses that need to walk a phone across networks.

The model is the one iOS imposes: the app owns the networks it configured and
nothing else. It does not scan, and it cannot turn the radio off or on.

## Platform Support

| Platform | network / subscribe | add / forget | addedSsids | requestJoin |
|----------|---------------------|--------------|------------|-------------|
| Android (minSdk 21) | yes | API 29+ (network suggestions); rejects below | API 30+; `[]` below | rejects |
| iOS (14+, see below) | yes | yes (`NEHotspotConfiguration`) | yes | yes |
| Desktop  | yes, without the SSID | rejects | rejects | rejects |

"Rejects" is the error `this Wi-Fi operation is not available on this
platform`, except `add` / `forget` below API 29 on Android, which reject with
`network suggestions need Android 10`.

## Installation

Pin a commit, in both Cargo and the JS package:

```toml
[dependencies]
tauri-plugin-wifi = { git = "https://github.com/dash-chat/tauri-plugin-wifi", rev = "<commit>" }
```

```json
"tauri-plugin-wifi-api": "github:dash-chat/tauri-plugin-wifi#<commit>"
```

The JS package's `dist-js` is not committed: its `prepare` script builds it on
install. pnpm 10 and later skip dependency build scripts unless allowed, so
allow this one in `pnpm-workspace.yaml`:

```yaml
allowBuilds:
  tauri-plugin-wifi-api@https://codeload.github.com/dash-chat/tauri-plugin-wifi/tar.gz/<commit>: true
```

Register the plugin, together with
[tauri-plugin-subscriptions](https://github.com/dash-chat/tauri-plugin-subscriptions),
which `subscribe_to_network` streams through:

```rust
fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_subscriptions::init())
        .plugin(tauri_plugin_wifi::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

`init()` returns a `TauriPlugin<Wry>`: the plugin runs on the Wry runtime
only.

### Permissions

`wifi:default` grants every command: `allow-network`,
`allow-subscribe-to-network`, `allow-added-ssids`, `allow-add`,
`allow-request-join` and `allow-forget`. Each is also available on its own,
so a capability can grant only what a platform supports; a desktop capability
needs just:

```json
"permissions": ["wifi:allow-network", "wifi:allow-subscribe-to-network"]
```

## Usage

```ts
import { add, addedSsids, forget, network, requestJoin } from 'tauri-plugin-wifi-api'
import type { AddedSsids, WifiNetwork } from 'tauri-plugin-wifi-api'
```

- `add(ssid, passphrase)` registers a network as the app's (an empty
  `passphrase` means an open network). On iOS it applies the configuration
  and joins at once, behind the system "join this network?" alert, resolving
  once the configuration is accepted rather than once the device is on it. On
  Android it is a suggestion the platform joins when it sees fit.
- `requestJoin(ssid, passphrase)` (iOS only) adds one, has the user asked, and
  resolves once the device is on it with an address, or rejects with why not:
  the user declining, or 90 s without being on it with an address. Every other
  platform rejects it as unsupported.
- `forget(ssid)` drops one from the app's networks; the OS then falls back to
  whatever the user has saved. A device that is on that network stays on it.
- `addedSsids()` lists the app's own, in range or not, as
  `AddedSsids`: `{ ssids: string[] }`.
- `network()` reads the interface as a `WifiNetwork`:
  `{ ssid, address, prefixLength }`, where `address` is the IPv4 of the Wi-Fi
  interface ("" while there is none), `prefixLength` its subnet's (0 while
  there is none), and `ssid` is "" when the device is on no network or the OS
  hides it (see the platform notes). The address is the reliable "on a
  network" signal.
- The `plugin:wifi|subscribe_to_network` command streams that same reading,
  now and on every change. It is a
  [tauri-plugin-subscriptions](https://github.com/dash-chat/tauri-plugin-subscriptions)
  subscription, read with `subscribe` from that plugin's own JS package:

  ```ts
  import { subscribe } from 'tauri-plugin-subscriptions'

  const networks = await subscribe<WifiNetwork>('plugin:wifi|subscribe_to_network')
  ```

### From Rust

The plugin manages a `Wifi<Wry>`, whose async methods mirror the commands and
return `tauri_plugin_wifi::Result`:

- `network()` -> `WifiNetwork`
- `watch_network()` -> `tokio::sync::watch::Receiver<WifiNetwork>`
- `added_ssids()` -> `AddedSsids`
- `add(AddArgs { ssid, passphrase })`
- `request_join(RequestJoinArgs { ssid, passphrase })`
- `forget(ForgetArgs { ssid })`

```rust
let mut network = app.state::<tauri_plugin_wifi::Wifi<tauri::Wry>>().watch_network().await?;
```

## Platform notes

- **iOS** needs the `com.apple.developer.networking.HotspotConfiguration` and
  `com.apple.developer.networking.wifi-info` entitlements on the host app (both
  self-serve; automatic signing adds them to the App ID). Every join shows a
  system "join this network?" alert. The Swift package declares iOS 13, but
  reading the network uses `NEHotspotNetwork.fetchCurrent`, which is iOS 14+,
  so iOS 14 is the effective minimum. `ssid` is "" for networks the app did
  not configure unless the app also holds location permission (see below).
- **Android** uses `WifiNetworkSuggestion`, so there is no `requestJoin`: a
  suggestion is joined when the platform picks it as the best candidate, and a
  network the user saved outranks it while in range. The user has to approve
  the app's suggestions once (`adb shell cmd wifi network-suggestions-set-user-approved <package>
  yes` does it from a harness). The `ACCESS_NETWORK_STATE`,
  `ACCESS_WIFI_STATE` and `CHANGE_WIFI_STATE` permissions are declared in the
  plugin's manifest and merged into the host app.
- **Desktop** reads the first up `Wireless80211` interface with an IPv4
  address and watches the interfaces for changes. It never knows the SSID and
  does not configure networks.

### Location permission and the SSID

The plugin neither declares nor requests location permission. Where the OS
gates the SSID behind it, the host app has to declare it
(`ACCESS_FINE_LOCATION` on Android, `NSLocationWhenInUseUsageDescription` on
iOS) and request it at runtime itself. Without it, `ssid` is "" on Android,
and on iOS for every network the app did not configure. On Android `ssid` is
also "" while Location is turned off on the device.

## License

[MIT](LICENSE)
