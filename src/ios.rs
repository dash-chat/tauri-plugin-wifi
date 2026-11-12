use serde::de::DeserializeOwned;
use tauri::{
  plugin::{PluginApi, PluginHandle},
  AppHandle, Runtime,
};

use crate::{AddArgs, AddedSsids, CurrentNetwork, ForgetArgs, RequestJoinArgs};

tauri::ios_plugin_binding!(init_plugin_wifi);

pub fn init<R: Runtime, C: DeserializeOwned>(
  _app: &AppHandle<R>,
  api: PluginApi<R, C>,
) -> crate::Result<Wifi<R>> {
  let handle = api.register_ios_plugin(init_plugin_wifi)?;
  Ok(Wifi(handle))
}

pub struct Wifi<R: Runtime>(PluginHandle<R>);

impl<R: Runtime> Wifi<R> {
  pub async fn current(&self) -> crate::Result<CurrentNetwork> {
    self
      .0
      .run_mobile_plugin_async("current", ())
      .await
      .map_err(Into::into)
  }

  pub async fn added_ssids(&self) -> crate::Result<AddedSsids> {
    self
      .0
      .run_mobile_plugin_async("addedSsids", ())
      .await
      .map_err(Into::into)
  }

  pub async fn add(&self, args: AddArgs) -> crate::Result<()> {
    self
      .0
      .run_mobile_plugin_async("add", args)
      .await
      .map_err(Into::into)
  }

  pub async fn request_join(&self, args: RequestJoinArgs) -> crate::Result<()> {
    self
      .0
      .run_mobile_plugin_async("requestJoin", args)
      .await
      .map_err(Into::into)
  }

  pub async fn forget(&self, args: ForgetArgs) -> crate::Result<()> {
    self
      .0
      .run_mobile_plugin_async("forget", args)
      .await
      .map_err(Into::into)
  }
}
