use std::time::Duration;

pub const NMCLI: &str = "nmcli";
pub const WIFI_TYPE: &str = "802-11-wireless";
pub const SSID_FIELD: &str = "802-11-wireless.ssid";

/// How long nmcli may take to connect, in seconds.
pub const CONNECT_TIMEOUT: &str = "30";

pub const CHECK_INTERVAL: Duration = Duration::from_secs(10);

/// The pause while the network is out of range or refuses to connect. Longer than the check interval, to
/// spare the Wi-Fi card and to keep a broken router from cutting off a working fallback again and again.
pub const RETRY_INTERVAL: Duration = Duration::from_secs(60);

pub const EXIT_USAGE: u8 = 2;
pub const USAGE: &str = "usage: wifi-keep <profile name or UUID>
List your saved profiles with: nmcli -f NAME,UUID,TYPE connection show";
