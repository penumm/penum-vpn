mod vpn_core;
mod socks_adapter;
mod controller;
mod config;

use anyhow::Result;
use std::sync::Arc;
use tokio::sync::Notify;

#[tokio::main]
async fn main() -> Result<()> {
    println!("Penum VPN Client starting...");
    
    // Load configuration
    let config = config::load_config()?;
    
    // Create a notification for graceful shutdown
    let shutdown_notify = Arc::new(Notify::new());
    let shutdown_clone = shutdown_notify.clone();
    
    // Set up Ctrl+C handler for graceful shutdown
    ctrlc::set_handler(move || {
        println!("Received shutdown signal...");
        shutdown_clone.notify_waiters();
    }).expect("Error setting Ctrl+C handler");
    
    // Start the VPN controller
    let controller = controller::Controller::new(config);
    controller.run(shutdown_notify).await?;
    
    println!("Penum VPN stopped");
    Ok(())
}