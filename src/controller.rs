use crate::config::Config;

pub struct Controller {
    config: Config,
}

impl Controller {
    pub fn new(config: Config) -> Self {
        Self { 
            config,
        }
    }

    pub async fn check_socks_availability(&self) -> bool {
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