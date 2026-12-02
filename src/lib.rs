//! The Wi-Fi network the device is on, and control over the ones the app
//! configured, for test harnesses that walk a phone across networks.
//!
//! The model is the one iOS imposes: an app owns the networks it configured
//! and nothing else. `add` registers one as the app's — the platform then
//! joins it when it sees fit, which on iOS is at once and on Android only
//! when nothing the user saved is in range — `request_join` (iOS only) adds
//! one, has the user asked, and returns once the device is on it or the
//! request failed, `forget` drops one (the OS then falls back to whatever the
//! user has saved), `added_ssids` lists the app's own, and `network` reads
//! the interface. The SSID in `network` is only known where the OS lets the
//! app see it — on iOS that is the networks the app configured itself — so
//! the address is the reliable "on a network" signal.
//! `subscribe_to_network` streams that same reading, now and on every change.
//! A desktop only reads: it has an address while a Wi-Fi interface does, and
//! never an SSID.
use serde::{Deserialize, Serialize};
use tauri::{
  plugin::{Builder, TauriPlugin},
  AppHandle, Manager, Runtime, Wry,
};
use tauri_plugin_subscriptions::subscription;
use tokio_stream::{wrappers::WatchStream, Stream};

#[cfg(target_os = "android")]
#[path = "android.rs"]
mod imp;
#[cfg(target_os = "ios")]
#[path = "ios.rs"]
mod imp;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[path = "desktop.rs"]
mod imp;
#[cfg(mobile)]
mod mobile;

mod error;

pub use error::{Error, Result};
pub use imp::Wifi;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WifiNetwork {
  /// The SSID the device is on, or "" when it is on none or the OS hides it.
  pub ssid: String,
  /// The IPv4 address of the Wi-Fi interface, or "" while it has none.
  pub address: String,
  /// The prefix length of that address's subnet, 0 while there is none.
  pub prefix_length: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddedSsids {
  /// The SSIDs this app added, in range or not.
  pub ssids: Vec<String>,
}

#[derive(Serialize)]
pub struct AddArgs {
  pub ssid: String,
  pub passphrase: String,
}

pub type RequestJoinArgs = AddArgs;

#[derive(Serialize)]
pub struct ForgetArgs {
  pub ssid: String,
}

#[tauri::command]
async fn network<R: Runtime>(app: AppHandle<R>) -> Result<WifiNetwork> {
  app.state::<Wifi<R>>().network().await
}

/// Streams the network the device is on, now and every time it changes.
#[subscription]
async fn subscribe_to_network(
  app: AppHandle,
) -> std::result::Result<impl Stream<Item = WifiNetwork>, Error> {
  let network = app.state::<Wifi<Wry>>().watch_network().await?;
  Ok(WatchStream::new(network))
}

#[tauri::command]
async fn added_ssids<R: Runtime>(app: AppHandle<R>) -> Result<AddedSsids> {
  app.state::<Wifi<R>>().added_ssids().await
}

/// Save `ssid` (an empty `passphrase` means an open network) as one of this
/// app's networks; the platform joins it when it sees fit.
#[tauri::command]
async fn add<R: Runtime>(app: AppHandle<R>, ssid: String, passphrase: String) -> Result<()> {
  app.state::<Wifi<R>>().add(AddArgs { ssid, passphrase }).await
}

/// Add `ssid`, have the user asked to join it, and resolve once the device
/// is on it with an address, or reject with why not. iOS only: no other
/// platform lets an app so much as ask.
#[tauri::command]
async fn request_join<R: Runtime>(
  app: AppHandle<R>,
  ssid: String,
  passphrase: String,
) -> Result<()> {
  app
    .state::<Wifi<R>>()
    .request_join(RequestJoinArgs { ssid, passphrase })
    .await
}

/// Drop `ssid` from this app's networks, leaving it if the device is on it.
#[tauri::command]
async fn forget<R: Runtime>(app: AppHandle<R>, ssid: String) -> Result<()> {
  app.state::<Wifi<R>>().forget(ForgetArgs { ssid }).await
}

/// For the Wry runtime only, which is what a `#[subscription]` streams to.
pub fn init() -> TauriPlugin<Wry> {
  Builder::new("wifi")
    .invoke_handler(tauri::generate_handler![
      network,
      subscribe_to_network,
      added_ssids,
      add,
      request_join,
      forget
    ])
    .setup(|app, api| {
      let wifi = imp::init(app, api)?;
      app.manage(wifi);
      Ok(())
    })
    .build()
}
