use serde::de::DeserializeOwned;
use tauri::{plugin::PluginApi, AppHandle, Runtime};

use crate::{AddArgs, AddedSsids, CurrentNetwork, ForgetArgs, RequestJoinArgs};

pub fn init<R: Runtime, C: DeserializeOwned>(
  app: &AppHandle<R>,
  _api: PluginApi<R, C>,
) -> crate::Result<Wifi<R>> {
  Ok(Wifi(app.clone()))
}

pub struct Wifi<R: Runtime>(#[allow(dead_code)] AppHandle<R>);

impl<R: Runtime> Wifi<R> {
  pub async fn current(&self) -> crate::Result<CurrentNetwork> {
    Err(crate::Error::Unsupported)
  }

  pub async fn added_ssids(&self) -> crate::Result<AddedSsids> {
    Err(crate::Error::Unsupported)
  }

  pub async fn add(&self, _args: AddArgs) -> crate::Result<()> {
    Err(crate::Error::Unsupported)
  }

  pub async fn request_join(&self, _args: RequestJoinArgs) -> crate::Result<()> {
    Err(crate::Error::Unsupported)
  }

  pub async fn forget(&self, _args: ForgetArgs) -> crate::Result<()> {
    Err(crate::Error::Unsupported)
  }
}
