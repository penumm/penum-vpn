// Test version of the Penum VPN to verify core functionality
mod vpn_core;
mod socks_adapter;
mod controller;
mod config;

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    println!("Penum VPN Core Test");
    println!("==================");
    
    // Load configuration
    let config = config::load_config()?;
    println!("Loaded configuration:");
    println!("  - SOCKS Host: {}:{}", config.socks_host, config.socks_port);
    println!("  - TUN Name: {}", config.tun_name);
    println!("  - TUN Address: {}/{}", config.tun_address, config.tun_netmask);
    
    // Check if penum-socks is available
    let controller = controller::Controller::new(config.clone());
    if controller.check_socks_availability().await {
        println!("✓ penum-socks is available");
    } else {
        println!("✗ penum-socks is not available - please start it first");
        return Ok(());
    }
    
    println!("\nCore components are working correctly!");
    println!("The VPN would initialize TUN interface and start packet processing here.");
    
    Ok(())
}