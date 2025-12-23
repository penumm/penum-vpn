use anyhow::Result;
use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Clone)]
pub struct SocksAdapter {
    socks_host: String,
    socks_port: u16,
}

impl SocksAdapter {
    pub fn new(
        socks_host: String,
        socks_port: u16,
    ) -> Self {
        Self {
            socks_host,
            socks_port,
        }
    }

    pub async fn connect_to_destination(&self, destination: &str) -> Result<TcpStream> {
        // Connect to the local SOCKS5 proxy (penum-socks)
        let address = format!("{}:{}", self.socks_host, self.socks_port);
        let mut stream = TcpStream::connect(address).await?;
        
        // Perform SOCKS5 handshake
        // 1. Send greeting (version 5, 1 auth method - no auth)
        stream.write_all(&[0x05, 0x01, 0x00]).await?;
        
        // 2. Read server choice
        let mut buffer = [0u8; 2];
        stream.read_exact(&mut buffer).await?;
        
        if buffer[0] != 0x05 || buffer[1] != 0x00 {
            return Err(anyhow::anyhow!("SOCKS5 handshake failed"));
        }
        
        // 3. Parse destination
        let parts: Vec<&str> = destination.split(':').collect();
        if parts.len() != 2 {
            return Err(anyhow::anyhow!("Invalid destination format"));
        }
        
        let ip: Vec<u8> = parts[0].split('.').map(|s| s.parse().unwrap_or(0)).collect();
        if ip.len() != 4 {
            return Err(anyhow::anyhow!("Invalid IP address"));
        }
        
        let port: u16 = parts[1].parse().map_err(|_| anyhow::anyhow!("Invalid port"))?;
        
        // 4. Send CONNECT request
        let mut request = vec![
            0x05, // SOCKS version
            0x01, // CONNECT command
            0x00, // Reserved
            0x01, // IPv4 address type
        ];
        
        // Add destination IP
        request.extend_from_slice(&ip);
        
        // Add destination port (network byte order)
        request.extend_from_slice(&port.to_be_bytes());
        
        stream.write_all(&request).await?;
        
        // 5. Read response
        let mut response = [0u8; 10];
        stream.read_exact(&mut response).await?;
        
        // Check response
        if response[0] != 0x05 || response[1] != 0x00 {
            return Err(anyhow::anyhow!("SOCKS5 connection failed"));
        }
        
        Ok(stream)
    }

    pub async fn send_packet(&self, packet: &[u8], destination: &str) -> Result<Vec<u8>> {
        // Establish a connection through SOCKS5 to the destination
        let mut stream = self.connect_to_destination(destination).await?;
        
        // Send the packet data
        stream.write_all(packet).await?;
        
        // Receive and return the response
        let mut response = vec![0u8; 1024];
        let n = stream.read(&mut response).await?;
        response.truncate(n);
        
        Ok(response)
    }
}