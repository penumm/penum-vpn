# Penum VPN Demo Guide

## Overview

This guide provides step-by-step instructions for demonstrating the Penum VPN client. The demo showcases how the VPN routes all OS traffic through the Penum privacy network.

## Prerequisites

1. **Rust Toolchain**: Install Rust 1.56 or higher
2. **Penum Network**: Access to a running Penum network (entry relays, middle relays, gateways)
3. **penum-socks**: The Penum SOCKS5 proxy must be available
4. **Administrator Privileges**: Required to create TUN interfaces
5. **Network Tools**: tcpdump, Wireshark, or similar packet analysis tools for verification

## Setup Instructions

### 1. Prepare the Penum Network

Ensure you have a running Penum network with:
- At least one entry relay
- At least one middle relay
- At least one gateway

Configure these components according to the Penum documentation.

### 2. Start penum-socks

Navigate to the penum-socks directory and start the proxy:

```bash
cd ../penum-socks
./target/release/penum-socks
```

Verify that penum-socks is listening on 127.0.0.1:1080:

```bash
netstat -an | grep 1080
```

### 3. Build penum-vpn

Navigate to the penum-vpn directory and build the project:

```bash
cd ../penum-vpn
cargo build --release
```

### 4. Configure penum-vpn

Create a penum.json configuration file with your Penum network details:

```json
{
  "entry_relays": [{"addr": "127.0.0.1:8080", "public_key": [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}],
  "middle_relays": [{"addr": "127.0.0.1:8081", "public_key": [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}],
  "gateways": [{"addr": "127.0.0.1:8082", "public_key": [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}],
  "destination": "127.0.0.1:9000",
  "protocol_version": 1
}
```

## Demo Execution

### 1. Baseline Network Traffic

Before starting the VPN, capture baseline network traffic:

```bash
sudo tcpdump -i any -w baseline.pcap
```

In another terminal, make a test connection:

```bash
curl https://httpbin.org/ip
```

Stop the tcpdump capture and analyze the packets to see the direct connection.

### 2. Start the VPN

Start the Penum VPN with administrator privileges:

```bash
sudo ./target/release/penum-vpn
```

The VPN should:
1. Create a TUN interface
2. Verify penum-socks availability
3. Start packet processing

### 3. Verify VPN Operation

With the VPN running, capture network traffic again:

```bash
sudo tcpdump -i any -w vpn_active.pcap
```

Make the same test connection:

```bash
curl https://httpbin.org/ip
```

Stop the tcpdump capture and analyze the packets. You should observe:
- Traffic routed through the TUN interface
- Connections to the local penum-socks (127.0.0.1:1080)
- No direct connections to external destinations

### 4. Verify Traffic Blocking

Stop penum-socks while the VPN is running:

```bash
# In another terminal, find and stop penum-socks
pkill penum-socks
```

Attempt another connection:

```bash
curl https://httpbin.org/ip
```

The request should time out, demonstrating the kill-switch behavior.

### 5. Stop the VPN

Press Ctrl+C to stop the VPN gracefully. Verify:
- TUN interface is cleaned up
- All resources are released
- No traffic leaks after shutdown

## Verification Tests

### Traffic Routing Verification

1. **Direct Connection Test**: 
   - Stop VPN
   - Capture traffic with tcpdump
   - Make HTTP request
   - Verify direct connection to destination

2. **VPN Routing Test**:
   - Start VPN
   - Capture traffic with tcpdump
   - Make same HTTP request
   - Verify traffic goes through TUN interface and penum-socks

### Packet Size Verification

Use Wireshark or tcpdump to verify:
- Original packet sizes are preserved
- No packet fragmentation introduced by VPN
- Consistent packet size distribution

### DNS Leak Test

1. Start VPN
2. Make DNS queries:
   ```bash
   nslookup google.com
   ```
3. Capture traffic and verify:
   - DNS queries go through VPN
   - No direct DNS server connections

### Kill-Switch Verification

1. Start VPN
2. Stop penum-socks
3. Attempt network connections
4. Verify all connections time out
5. Restart penum-socks
6. Verify VPN resumes normal operation

## Troubleshooting

### Common Issues

1. **Permission Denied**: Ensure you're running with administrator privileges
2. **TUN Interface Creation Failed**: Check TUN driver installation
3. **penum-socks Connection Failed**: Verify penum-socks is running and accessible
4. **No Network Connectivity**: Check routing table modifications

### Debugging Tips

1. **Enable Verbose Logging**: Modify the application to add debug output
2. **Check System Logs**: Look for TUN interface related messages
3. **Network Interface Status**: Use ifconfig/ip to check TUN interface status
4. **Port Availability**: Verify penum-socks is listening on the correct port

## Expected Results

A successful demo should show:
- All OS traffic routed through the Penum network
- No direct Internet connections when VPN is active
- Proper kill-switch behavior when penum-socks is unavailable
- Preserved packet sizes with no modification
- DNS queries routed through the VPN
- Graceful startup and shutdown

## Limitations of the Demo

This demo represents a simplified scenario:
- Single-user environment
- Controlled network conditions
- Basic connectivity testing
- Limited performance evaluation

For production evaluation, additional testing would be required including:
- Multi-user scenarios
- High-throughput traffic
- Extended uptime testing
- Various network conditions