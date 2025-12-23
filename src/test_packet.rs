// Test module for packet processing functions
use crate::vpn_core::extract_destination;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_destination_ipv4_tcp() {
        // Create a sample IPv4 TCP packet
        let mut packet = vec![0u8; 40]; // 20 bytes IP header + 20 bytes TCP header
        
        // IP Header (20 bytes)
        packet[0] = 0x45; // Version (4) + IHL (5)
        packet[9] = 6;    // Protocol (TCP)
        packet[16] = 192; // Destination IP: 192.168.1.1
        packet[17] = 168;
        packet[18] = 1;
        packet[19] = 1;
        
        // TCP Header (20 bytes)
        packet[20] = 0x12; // Source port: 443 (HTTPS)
        packet[21] = 0xBB;
        packet[22] = 0x01; // Destination port: 8080
        packet[23] = 0x10;
        
        let result = extract_destination(&packet);
        assert_eq!(result, Some("192.168.1.1:8080".to_string()));
    }

    #[test]
    fn test_extract_destination_ipv4_udp() {
        // Create a sample IPv4 UDP packet
        let mut packet = vec![0u8; 28]; // 20 bytes IP header + 8 bytes UDP header
        
        // IP Header (20 bytes)
        packet[0] = 0x45; // Version (4) + IHL (5)
        packet[9] = 17;   // Protocol (UDP)
        packet[16] = 8;   // Destination IP: 8.8.8.8 (Google DNS)
        packet[17] = 8;
        packet[18] = 8;
        packet[19] = 8;
        
        // UDP Header (8 bytes)
        packet[20] = 0x12; // Source port: 443
        packet[21] = 0xBB;
        packet[22] = 0x00; // Destination port: 53 (DNS)
        packet[23] = 0x35;
        
        let result = extract_destination(&packet);
        assert_eq!(result, Some("8.8.8.8:53".to_string()));
    }

    #[test]
    fn test_extract_destination_invalid_packet() {
        // Test with packet too short
        let packet = vec![0u8; 10];
        let result = extract_destination(&packet);
        assert_eq!(result, None);
    }

    #[test]
    fn test_extract_destination_ipv6() {
        // Test with IPv6 packet (should return None as we only support IPv4)
        let mut packet = vec![0u8; 40];
        packet[0] = 0x60; // Version (6)
        let result = extract_destination(&packet);
        assert_eq!(result, None);
    }
}