use crate::config::Config;
use crate::vpn_core::VpnCore;
use anyhow::Result;
use std::sync::Arc;
use tokio::sync::Notify;

pub struct Controller {
    config: Config,
}

impl Controller {
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    pub async fn run(&self, shutdown_notify: Arc<Notify>) -> Result<()> {
        println!("Starting Penum VPN controller...");

        // Check if penum-socks is available
        if !self.check_socks_availability().await {
            return Err(anyhow::anyhow!("penum-socks is not available. Please start penum-socks first."));
        }

        // Initialize VPN core
        let mut vpn_core = VpnCore::new(self.config.clone())?;
        
        // Start the VPN
        vpn_core.start().await?;
        
        println!("VPN started successfully");
        
        // Wait for shutdown signal
        shutdown_notify.notified().await;
        
        // Stop the VPN
        vpn_core.stop().await?;
        
        Ok(())
    }

    async fn check_socks_availability(&self) -> bool {
        use tokio::net::TcpStream;
        use std::time::Duration;

        let address = format!("{}:{}", self.config.socks_host, self.config.socks_port);
        
        // Try to connect to the SOCKS proxy with a timeout
        match tokio::time::timeout(
            Duration::from_secs(5),
            TcpStream::connect(&address)
        ).await {
            Ok(Ok(_)) => {
                println!("Successfully connected to penum-socks at {}", address);
                true
            },
            _ => {
                println!("Failed to connect to penum-socks at {}", address);
                false
            }
        }
    }
}