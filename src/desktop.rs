use if_watch::tokio::IfWatcher;
use netdev::{interface::types::InterfaceType, Interface};
use serde::de::DeserializeOwned;
use tauri::{plugin::PluginApi, AppHandle, Runtime};
use tokio::sync::watch;
use tokio_stream::StreamExt;

use crate::{AddArgs, AddedSsids, ForgetArgs, RequestJoinArgs, WifiNetwork};

pub fn init<R: Runtime, C: DeserializeOwned>(
  app: &AppHandle<R>,
  _api: PluginApi<R, C>,
) -> crate::Result<Wifi<R>> {
  let (network_tx, network) = watch::channel(wifi_network(&netdev::get_interfaces()));
  let mut interface_changes = {
    let _in_runtime = tauri::async_runtime::handle().inner().enter();
    IfWatcher::new()?
  };
  tauri::async_runtime::spawn(async move {
    while interface_changes.next().await.is_some() {
      let now = wifi_network(&netdev::get_interfaces());
      network_tx.send_if_modified(|network| std::mem::replace(network, now.clone()) != now);
    }
  });
  Ok(Wifi {
    _app: app.clone(),
    network,
  })
}

/// A desktop only reads its interfaces: nothing tells it the SSID without
/// extra permissions, and it does not configure networks.
fn wifi_network(interfaces: &[Interface]) -> WifiNetwork {
  interfaces
    .iter()
    .filter(|interface| interface.if_type == InterfaceType::Wireless80211 && interface.is_up())
    .find_map(|interface| interface.ipv4.first())
    .map(|address| WifiNetwork {
      ssid: String::new(),
      address: address.addr().to_string(),
      prefix_length: address.prefix_len().into(),
    })
    .unwrap_or_default()
}

pub struct Wifi<R: Runtime> {
  _app: AppHandle<R>,
  network: watch::Receiver<WifiNetwork>,
}

impl<R: Runtime> Wifi<R> {
  pub async fn network(&self) -> crate::Result<WifiNetwork> {
    Ok(self.network.borrow().clone())
  }

  pub async fn watch_network(&self) -> crate::Result<watch::Receiver<WifiNetwork>> {
    Ok(self.network.clone())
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

#[cfg(test)]
mod tests {
  use std::net::Ipv4Addr;

  use netdev::{
    interface::{flags::IFF_UP, types::InterfaceType},
    ipnet::Ipv4Net,
    Interface,
  };

  use super::wifi_network;
  use crate::WifiNetwork;

  const UP: u32 = IFF_UP as u32;

  fn interface(if_type: InterfaceType, flags: u32, address: Option<Ipv4Addr>) -> Interface {
    Interface {
      if_type,
      flags,
      ipv4: address
        .map(|address| Ipv4Net::new(address, 24).unwrap())
        .into_iter()
        .collect(),
      ..Interface::dummy()
    }
  }

  #[test]
  fn reads_the_address_of_the_wifi_interface() {
    let cable = interface(InterfaceType::Ethernet, UP, Some(Ipv4Addr::new(10, 0, 0, 2)));
    let wifi = interface(
      InterfaceType::Wireless80211,
      UP,
      Some(Ipv4Addr::new(192, 168, 1, 19)),
    );

    assert_eq!(
      wifi_network(&[cable, wifi]),
      WifiNetwork {
        ssid: String::new(),
        address: "192.168.1.19".into(),
        prefix_length: 24,
      }
    );
  }

  #[test]
  fn a_cable_is_not_a_wifi_network() {
    let cable = interface(InterfaceType::Ethernet, UP, Some(Ipv4Addr::new(10, 0, 0, 2)));

    assert_eq!(wifi_network(&[cable]), WifiNetwork::default());
  }

  #[test]
  fn a_wifi_interface_without_an_address_is_on_no_network() {
    let associating = interface(InterfaceType::Wireless80211, UP, None);
    let down = interface(
      InterfaceType::Wireless80211,
      0,
      Some(Ipv4Addr::new(192, 168, 1, 19)),
    );

    assert_eq!(wifi_network(&[associating, down]), WifiNetwork::default());
  }
}
