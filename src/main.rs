// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod vpn_core;
mod socks_adapter;
mod controller;
mod config;

use anyhow::Result;
use std::sync::{Arc, Mutex};
use vpn_core::VpnCore;
// use config::Config;

// Application state for Tauri
#[derive(Clone)]
pub struct AppState {
    status: Arc<Mutex<String>>,
    relay_count: Arc<Mutex<u32>>,
    latency: Arc<Mutex<u32>>,
    vpn_core: Arc<Mutex<Option<VpnCore>>>,
}

// Tauri command to greet (for testing)
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

// Tauri command to connect to VPN
#[tauri::command]
async fn connect_vpn(state: tauri::State<'_, AppState>) -> Result<String, String> {
    println!("VPN Connect command received");
    
    // Load configuration
    let config = config::load_config().map_err(|e| e.to_string())?;
    
    // Check if penum-socks is available
    if !controller::Controller::new(config.clone()).check_socks_availability().await {
        return Err("penum-socks is not available. Please start penum-socks first.".to_string());
    }
    
    // Create and start VPN core
    let mut vpn_core = VpnCore::new(config).map_err(|e| e.to_string())?;
    vpn_core.start().await.map_err(|e| e.to_string())?;
    
    // Store VPN core in state for later use
    {
        let mut vpn_core_state = state.vpn_core.lock().unwrap();
        *vpn_core_state = Some(vpn_core);
    }
    
    // Update status
    {
        let mut status = state.status.lock().unwrap();
        *status = "Connected".to_string();
    }
    
    // Update relay count and latency from VPN core
    if let Some(vpn_core) = { 
        let vpn_core_state = state.vpn_core.lock().unwrap();
        vpn_core_state.as_ref().cloned()
    } {
        // Update stats immediately
        vpn_core.update_stats().await;
        
        let relay_count_value = vpn_core.get_relay_count();
        let latency_value = vpn_core.get_latency();
        
        {
            let mut relay_count = state.relay_count.lock().unwrap();
            *relay_count = relay_count_value;
            
            let mut latency = state.latency.lock().unwrap();
            *latency = latency_value;
        }
    }
    
    Ok("VPN connected".to_string())
}

// Tauri command to disconnect from VPN
#[tauri::command]
async fn disconnect_vpn(state: tauri::State<'_, AppState>) -> Result<String, String> {
    println!("VPN Disconnect command received");
    
    // Stop the actual VPN core here
    {
        let vpn_core_option = {
            let mut vpn_core_state = state.vpn_core.lock().unwrap();
            vpn_core_state.take()
        };
        
        if let Some(mut vpn_core) = vpn_core_option {
            vpn_core.stop().await.map_err(|e| e.to_string())?;
        }
    }
    
    // Update status
    {
        let mut status = state.status.lock().unwrap();
        *status = "Disconnected".to_string();
    }
    
    // Reset relay count and latency
    {
        let mut relay_count = state.relay_count.lock().unwrap();
        *relay_count = 0;
        
        let mut latency = state.latency.lock().unwrap();
        *latency = 0;
    }
    
    Ok("VPN disconnected".to_string())
}

// Tauri command to get VPN status
#[tauri::command]
async fn get_status(state: tauri::State<'_, AppState>) -> Result<String, String> {
    let status = state.status.lock().unwrap();
    Ok(status.clone())
}

// Tauri command to get relay count
#[tauri::command]
async fn get_relay_count(state: tauri::State<'_, AppState>) -> Result<u32, String> {
    // Update stats from VPN core if available and return fresh value
    if let Some(vpn_core) = { 
        let vpn_core_state = state.vpn_core.lock().unwrap();
        vpn_core_state.as_ref().cloned()
    } {
        vpn_core.update_stats().await;
        Ok(vpn_core.get_relay_count())
    } else {
        let relay_count = state.relay_count.lock().unwrap();
        Ok(*relay_count)
    }
}

// Tauri command to get latency
#[tauri::command]
async fn get_latency(state: tauri::State<'_, AppState>) -> Result<u32, String> {
    // Update stats from VPN core if available and return fresh value
    if let Some(vpn_core) = { 
        let vpn_core_state = state.vpn_core.lock().unwrap();
        vpn_core_state.as_ref().cloned()
    } {
        vpn_core.update_stats().await;
        Ok(vpn_core.get_latency())
    } else {
        let latency = state.latency.lock().unwrap();
        Ok(*latency)
    }
}

// Tauri command to get country information
#[tauri::command]
async fn get_country_info(state: tauri::State<'_, AppState>) -> Result<String, String> {
    if let Some(vpn_core) = { 
        let vpn_core_state = state.vpn_core.lock().unwrap();
        vpn_core_state.as_ref().cloned()
    } {
        match vpn_core.get_real_country_info().await {
            Ok(country) => Ok(country),
            Err(_) => Ok(vpn_core.get_country_info()), // fallback
        }
    } else {
        Ok("Disconnected".to_string())
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize application state
    let state = AppState {
        status: Arc::new(Mutex::new("Disconnected".to_string())),
        relay_count: Arc::new(Mutex::new(0)),
        latency: Arc::new(Mutex::new(0)),
        vpn_core: Arc::new(Mutex::new(None)),
    };
    
    // Start Tauri application
    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            greet,
            connect_vpn,
            disconnect_vpn,
            get_status,
            get_relay_count,
            get_latency,
            get_country_info
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
    
    Ok(())
}