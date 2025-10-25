use serde::{Deserialize, Serialize};
use smoltcp::wire::Ipv4Address;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub enum TunnelType {
    #[default] None,
    ANALYSIS,
    GRE,
    UDP_TUN,
    Wireguard,
}

#[allow(dead_code)]
pub struct WGCryptoKey {
    public_key: String,
    private_key: String
}

// This data structure is used to send/recevie with a namedPipe and using the real data type.
#[derive(Default, Debug, Clone, Deserialize, Serialize)]
pub struct TunnelConfig {
    #[serde(with = "serde_ipv4")]
    pub wg_server_ipv4_addr: Ipv4Address,
    #[serde(with = "serde_ipv4")]
    pub wg_server_virtual_ip: Ipv4Address,
    
    #[serde(with = "serde_ipv4")]
    pub network_adapter_ipv4: Ipv4Address,
    #[serde(with = "serde_ipv4")]
    pub udp_tunnel_virtual_ipv4: Ipv4Address,

    pub public_key: String,
    pub private_key: String,
    pub network_adapter_name: String,

    pub gateway_mac_address: [u8; 6],
    pub nic_mac_address: [u8; 6],
    pub tunnel_type: TunnelType,
}

// This data structure is used to display the Config type to a user interface view.
#[derive(Default, Debug, Clone, Deserialize, Serialize)]
pub struct TunnelConfigView {
    pub wg_server_ipv4_addr: String,
    pub wg_server_virtual_ip: String,
    pub network_adapter_ipv4: String,
    pub public_key: String,
    pub private_key: String,
    pub network_adapter_name: String,
    pub gateway_mac_address: [u8; 6],
    pub nic_mac_address: [u8; 6],
}

impl TunnelConfigView {

    #[allow(dead_code)]
    pub fn new(cfg: TunnelConfig) -> Self {

        TunnelConfigView { 
            wg_server_ipv4_addr: cfg.wg_server_ipv4_addr.to_string(),
            wg_server_virtual_ip: cfg.wg_server_virtual_ip.to_string(), 
            network_adapter_ipv4: cfg.network_adapter_ipv4.to_string(), 
            public_key: cfg.public_key, 
            private_key: cfg.private_key, 
            network_adapter_name: cfg.network_adapter_name, 
            gateway_mac_address: cfg.gateway_mac_address, 
            nic_mac_address: cfg.nic_mac_address 
        }
    }

}

pub mod serde_ipv4 {
    use std::str::FromStr;

    use serde::{de, Deserializer, Serializer};

    use super::*;

    pub fn serialize<S>(addr: &Ipv4Address, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&addr.to_string())
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Ipv4Address, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Ipv4Address::from_str(&s)
            .map_err(|_| de::Error::custom(format!("Invalid IPv4 address: {}", s)))
    }
}

#[allow(dead_code)]
pub fn mac_address_to_string(bytes: &[u8;6]) -> String {
    let result = bytes
                    .iter()
                    .map(|b| format!("{:02X}", b))
                    .collect::<Vec<_>>()
                    .join(":");

    result
}

