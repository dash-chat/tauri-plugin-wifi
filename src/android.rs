use serde::de::DeserializeOwned;
use tauri::{
  plugin::{PluginApi, PluginHandle},
  AppHandle, Runtime,
};

use crate::{AddArgs, AddedSsids, CurrentNetwork, ForgetArgs, RequestJoinArgs};

pub fn init<R: Runtime, C: DeserializeOwned>(
  _app: &AppHandle<R>,
  api: PluginApi<R, C>,
) -> crate::Result<Wifi<R>> {
  let handle = api.register_android_plugin("org.dashchat.wifi", "WifiPlugin")?;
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

  /// Android lets an app suggest a network, not ask to switch to one: a
  /// network the user saved outranks every suggestion while it is in range.
  pub async fn request_join(&self, _args: RequestJoinArgs) -> crate::Result<()> {
    Err(crate::Error::Unsupported)
  }

  pub async fn forget(&self, args: ForgetArgs) -> crate::Result<()> {
    self
      .0
      .run_mobile_plugin_async("forget", args)
      .await
      .map_err(Into::into)
  }
}
