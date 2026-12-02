use serde::de::DeserializeOwned;
use tauri::{
  plugin::{PluginApi, PluginHandle},
  AppHandle, Runtime,
};

use tokio::sync::{watch, OnceCell};

use crate::{AddArgs, AddedSsids, ForgetArgs, RequestJoinArgs, WifiNetwork};

tauri::ios_plugin_binding!(init_plugin_wifi);

pub fn init<R: Runtime, C: DeserializeOwned>(
  _app: &AppHandle<R>,
  api: PluginApi<R, C>,
) -> crate::Result<Wifi<R>> {
  let handle = api.register_ios_plugin(init_plugin_wifi)?;
  Ok(Wifi {
    handle,
    network: OnceCell::new(),
  })
}

pub struct Wifi<R: Runtime> {
  handle: PluginHandle<R>,
  network: OnceCell<watch::Receiver<WifiNetwork>>,
}

impl<R: Runtime> Wifi<R> {
  pub async fn watch_network(&self) -> crate::Result<watch::Receiver<WifiNetwork>> {
    self
      .network
      .get_or_try_init(|| crate::mobile::watch_network(&self.handle))
      .await
      .cloned()
  }

  pub async fn network(&self) -> crate::Result<WifiNetwork> {
    self
      .handle
      .run_mobile_plugin_async("network", ())
      .await
      .map_err(Into::into)
  }

  pub async fn added_ssids(&self) -> crate::Result<AddedSsids> {
    self
      .handle
      .run_mobile_plugin_async("addedSsids", ())
      .await
      .map_err(Into::into)
  }

  pub async fn add(&self, args: AddArgs) -> crate::Result<()> {
    self
      .handle
      .run_mobile_plugin_async("add", args)
      .await
      .map_err(Into::into)
  }

  pub async fn request_join(&self, args: RequestJoinArgs) -> crate::Result<()> {
    self
      .handle
      .run_mobile_plugin_async("requestJoin", args)
      .await
      .map_err(Into::into)
  }

  pub async fn forget(&self, args: ForgetArgs) -> crate::Result<()> {
    self
      .handle
      .run_mobile_plugin_async("forget", args)
      .await
      .map_err(Into::into)
  }
}
