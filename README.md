# Penum VPN Client

A production-grade VPN client that routes all OS traffic through the Penum privacy network via a local SOCKS5 proxy.

## Overview

Penum VPN is a real, functional VPN client that provides network privacy by routing all operating system traffic through the Penum protocol. It works by capturing IP packets through a TUN interface and forwarding them through a local SOCKS5 proxy (penum-socks) that connects to the Penum network.

## Architecture

```
OS Traffic
 → TUN Interface
 → VPN Core (Rust)
 → SOCKS5 Adapter
 → penum-socks (127.0.0.1:1080)
 → Penum Network
```

## Components

1. **VPN Core** (Rust) - Manages the TUN interface and packet routing
2. **SOCKS Integration** - Connects to local penum-socks only
3. **Controller** - Manages VPN lifecycle and health checks
4. **UI** (Tauri + React) - Minimal user interface for controlling the VPN

## Security Model

- No packet size modification
- No traffic logging
- DNS routed through VPN to prevent leaks
- Kill-switch behavior on failure
- Explicit permission prompts

## Requirements

- Rust 1.56+
- penum-socks running locally on 127.0.0.1:1080
- Appropriate permissions to create TUN interfaces (administrator/root access on some systems)

## Installation

```bash
# Clone the repository
git clone https://github.com/penumm/penum-vpn.git
cd penum-vpn

# Build the project
cargo build --release
```

## Usage

1. Start penum-socks:
   ```bash
   cd ../penum-socks
   ./target/release/penum-socks
   ```

2. Run the VPN client:
   ```bash
   cd ../penum-vpn
   sudo ./target/release/penum-vpn
   ```

Note: Administrator/root privileges are typically required to create TUN interfaces.

## Documentation

- [ARCHITECTURE.md](ARCHITECTURE.md) - Detailed system architecture
- [SECURITY_MODEL.md](SECURITY_MODEL.md) - Security considerations and threat model
- [LIMITATIONS.md](LIMITATIONS.md) - Known limitations and constraints
- [DEMO_GUIDE.md](DEMO_GUIDE.md) - Instructions for demonstration setup

## Disclaimer

This is a demonstration product. While it provides real VPN functionality, it is intended for educational and demonstration purposes. The anonymity guarantees are provided by the underlying Penum protocol, not by this VPN client itself.