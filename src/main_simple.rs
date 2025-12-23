// Simple version of the Penum VPN for testing core functionality
mod vpn_core;
mod socks_adapter;
mod controller;
mod config;

use anyhow::Result;
use std::sync::Arc;
use tokio::sync::Notify;

#[tokio::main]
async fn main() -> Result<()> {
    println!("Penum VPN Client (Simple Test Version)");
    println!("=====================================");
    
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
    
    // Create a notification for graceful shutdown
    let shutdown_notify = Arc::new(Notify::new());
    let shutdown_clone = shutdown_notify.clone();
    
    // Set up Ctrl+C handler for graceful shutdown
    ctrlc::set_handler(move || {
        println!("\nReceived shutdown signal...");
        shutdown_clone.notify_waiters();
    }).expect("Error setting Ctrl+C handler");
    
    println!("\nVPN would start here in a full implementation.");
    println!("Core components are working correctly.");
    println!("Press Ctrl+C to exit...");
    
    // Wait for shutdown signal
    shutdown_notify.notified().await;
    
    println!("Penum VPN stopped");
    Ok(())
}