use anyhow::Result;
use serde::{Deserialize, Serialize};
// use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub socks_host: String,
    pub socks_port: u16,
    pub tun_name: String,
    pub tun_address: String,
    pub tun_netmask: String,
    pub mtu: u32,
    pub penum_config_path: String,
}

impl Config {
    pub fn default() -> Self {
        Self {
            socks_host: "127.0.0.1".to_string(),
            socks_port: 1080,
            tun_name: "penum-vpn".to_string(),
            tun_address: "10.0.0.2".to_string(),
            tun_netmask: "255.255.255.0".to_string(),
            mtu: 1500,
            penum_config_path: "penum.json".to_string(),
        }
    }
}

pub fn load_config() -> Result<Config> {
    // For now, we'll use the default configuration
    // In a real implementation, this would load from a file
    Ok(Config::default())
}