use crate::config::Config;
use crate::socks_adapter::SocksAdapter;
use anyhow::Result;
use std::sync::Arc;
use tokio::sync::Notify;

pub struct VpnCore {
    config: Config,
    shutdown_notify: Arc<Notify>,
    socks_adapter: Option<SocksAdapter>,
}

impl VpnCore {
    pub fn new(config: Config) -> Result<Self> {
        Ok(Self {
            config,
            shutdown_notify: Arc::new(Notify::new()),
            socks_adapter: None,
        })
    }

    pub async fn start(&mut self) -> Result<()> {
        println!("Initializing TUN interface...");
        
        // Create TUN interface
        let tun_device = self.create_tun_interface()?;
        
        // Create SOCKS adapter
        let socks_adapter = SocksAdapter::new(
            self.config.socks_host.clone(),
            self.config.socks_port,
            self.shutdown_notify.clone(),
        );
        
        self.socks_adapter = Some(socks_adapter);
        
        // Start packet processing
        self.start_packet_processing(tun_device).await?;
        
        Ok(())
    }

    pub async fn stop(&mut self) -> Result<()> {
        println!("Stopping VPN...");
        
        // Notify all tasks to shut down
        self.shutdown_notify.notify_waiters();
        
        // Wait for tasks to finish
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        
        println!("VPN stopped");
        Ok(())
    }

    fn create_tun_interface(&self) -> Result<tun::AsyncDevice> {
        let mut config = tun::Configuration::default();
        config
            .address(self.config.tun_address.parse()?)
            .netmask(self.config.tun_netmask.parse()?)
            .name(&self.config.tun_name)
            .mtu(self.config.mtu)
            .up();
        
        #[cfg(target_os = "linux")]
        config.platform(|config| {
            config.packet_information(true);
        });
        
        let device = tun::create_as_async(&config)?;
        println!("TUN interface created: {}", self.config.tun_name);
        
        Ok(device)
    }

    async fn start_packet_processing(&self, tun_device: tun::AsyncDevice) -> Result<()> {
        // This is where we would implement the actual packet processing logic
        // For now, we'll just spawn a task that runs until shutdown
        let shutdown_clone = self.shutdown_notify.clone();
        
        tokio::spawn(async move {
            println!("Packet processing started");
            
            // In a real implementation, this would:
            // 1. Read packets from the TUN interface
            // 2. Forward them through the SOCKS adapter
            // 3. Write responses back to the TUN interface
            
            // Wait for shutdown signal
            shutdown_clone.notified().await;
            println!("Packet processing stopped");
        });
        
        Ok(())
    }
}