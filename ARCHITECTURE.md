# Penum VPN Architecture

## System Overview

The Penum VPN client is designed as a layered system that captures OS network traffic and routes it through the Penum privacy network. The architecture follows a clear separation of concerns with distinct components handling specific responsibilities.

## Component Diagram

```
┌─────────────────┐    ┌──────────────┐    ┌────────────────┐
│   OS Network    │────│  TUN Device  │────│  VPN Core      │
└─────────────────┘    └──────────────┘    └────────────────┘
                                              │
                                              ▼
                                      ┌────────────────┐
                                      │ SOCKS Adapter  │
                                      └────────────────┘
                                              │
                                              ▼
                                      ┌────────────────┐
                                      │ penum-socks    │
                                      └────────────────┘
                                              │
                                              ▼
                                      ┌────────────────┐
                                      │ Penum Network  │
                                      └────────────────┘
```

## Module Breakdown

### 1. Main Application (main.rs)
- Entry point for the application
- Sets up graceful shutdown handling
- Initializes and orchestrates other components

### 2. Configuration (config.rs)
- Manages VPN configuration
- Defines TUN interface parameters
- Specifies SOCKS proxy connection details

### 3. Controller (controller.rs)
- Manages the VPN lifecycle
- Performs health checks on dependencies
- Ensures penum-socks is available before starting
- Coordinates startup and shutdown procedures

### 4. VPN Core (vpn_core.rs)
- Creates and manages the TUN interface
- Handles packet capture and injection
- Coordinates packet processing workflows
- Implements fail-closed behavior

### 5. SOCKS Adapter (socks_adapter.rs)
- Interfaces with the local penum-socks proxy
- Translates IP packets to SOCKS5 requests
- Manages connection establishment and data transfer

### 6. UI Layer (Tauri + Next.js)
- Provides the desktop UI using Tauri with an embedded Next.js frontend
- Displays connection status, relay count, latency, and location
- Talks to the Rust backend via Tauri commands for real-time updates

## Data Flow

1. **Packet Capture**: OS traffic is intercepted by the TUN interface
2. **Packet Processing**: VPN Core reads packets from the TUN interface
3. **Destination Resolution**: Packets are parsed to determine destination
4. **SOCKS Connection**: SOCKS Adapter establishes connection through penum-socks
5. **Data Transfer**: Packet data is sent through the Penum network
6. **Response Handling**: Responses are received and injected back into the TUN interface
7. **OS Delivery**: Responses are delivered to the originating applications

## Cross-Platform Considerations

The VPN client is designed to work across multiple platforms with platform-specific adaptations:

- **Linux**: Uses standard TUN/TAP interfaces
- **Windows**: Uses Wintun or similar TUN driver
- **macOS**: Uses utun interfaces

Platform-specific code is encapsulated to maintain clean abstractions.

## Security Boundaries

1. **Network Isolation**: All traffic must go through penum-socks; no direct Internet access
2. **Process Isolation**: VPN Core runs in isolated context from UI
3. **Data Flow Control**: Strict unidirectional data flows where appropriate
4. **Failure Containment**: Fail-closed behavior prevents traffic leaks

## Performance Considerations

1. **Buffer Management**: Efficient packet buffering to minimize latency
2. **Connection Pooling**: Reuse of SOCKS connections where appropriate
3. **Asynchronous Processing**: Non-blocking I/O operations throughout
4. **Resource Management**: Proper cleanup of system resources on shutdown