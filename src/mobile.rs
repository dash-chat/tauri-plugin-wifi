use serde::Serialize;
use tauri::{
  ipc::{Channel, InvokeResponseBody},
  plugin::PluginHandle,
  Runtime,
};
use tokio::sync::watch;

use crate::WifiNetwork;

#[derive(Serialize)]
struct WatchNetworkArgs {
  channel: Channel<InvokeResponseBody>,
}

/// Has the native side report the network the device is on, now and on every change,
/// for as long as the app lives.
pub async fn watch_network<R: Runtime>(
  handle: &PluginHandle<R>,
) -> crate::Result<watch::Receiver<WifiNetwork>> {
  let (network_tx, network) = watch::channel(WifiNetwork::default());
  let channel = Channel::new(move |reported: InvokeResponseBody| {
    let reported: WifiNetwork = reported.deserialize()?;
    network_tx.send_if_modified(|network| std::mem::replace(network, reported.clone()) != reported);
    Ok(())
  });
  handle
    .run_mobile_plugin_async::<()>("watchNetwork", WatchNetworkArgs { channel })
    .await?;
  Ok(network)
}
