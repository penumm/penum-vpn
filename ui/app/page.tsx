'use client'

import { useState, useEffect } from 'react'

// Declare the Tauri API
declare global {
  interface Window {
    __TAURI__: any
  }
}

export default function Home() {
  const [status, setStatus] = useState('Disconnected')
  const [relayCount, setRelayCount] = useState(0)
  const [latency, setLatency] = useState(0)
  const [country, setCountry] = useState('')

  // Check if we're running in Tauri
  const isTauri = typeof window !== 'undefined' && window.__TAURI__

  // Update UI based on status
  const updateStatus = (newStatus: string) => {
    setStatus(newStatus)
  }

  // Update statistics
  const updateStats = async () => {
    try {
      if (isTauri) {
        const { invoke } = window.__TAURI__.tauri
        const relayCount = await invoke('get_relay_count')
        const latency = await invoke('get_latency')
        const country = await invoke('get_country_info')
        setRelayCount(relayCount)
        setLatency(latency)
        setCountry(country)
      } else {
        // Simulate values for web development
        setRelayCount(3)
        setLatency(75)
        setCountry('Local')
      }
    } catch (error) {
      console.error('Failed to update stats:', error)
    }
  }

  // Connect to VPN
  const connect = async () => {
    try {
      updateStatus('Connecting')
      if (isTauri) {
        const { invoke } = window.__TAURI__.tauri
        await invoke('connect_vpn')
        updateStatus('Connected')
        await updateStats()
      } else {
        // Simulate connection for web development
        await new Promise(resolve => setTimeout(resolve, 1000))
        updateStatus('Connected')
        await updateStats()
      }
    } catch (error) {
      console.error('Connection failed:', error)
      updateStatus('Disconnected')
      if (isTauri) {
        alert('Failed to connect: ' + error)
      }
    }
  }

  // Disconnect from VPN
  const disconnect = async () => {
    try {
      if (isTauri) {
        const { invoke } = window.__TAURI__.tauri
        await invoke('disconnect_vpn')
        updateStatus('Disconnected')
        setRelayCount(0)
        setLatency(0)
        setCountry('')
      } else {
        // Simulate disconnection for web development
        updateStatus('Disconnected')
        setRelayCount(0)
        setLatency(0)
        setCountry('')
      }
    } catch (error) {
      console.error('Disconnection failed:', error)
      if (isTauri) {
        alert('Failed to disconnect: ' + error)
      }
    }
  }

  // Initialize and set up real-time polling
  useEffect(() => {
    const init = async () => {
      try {
        if (isTauri) {
          const { invoke } = window.__TAURI__.tauri
          const status = await invoke('get_status')
          updateStatus(status)
          await updateStats()
        }
      } catch (error) {
        console.error('Failed to get initial status:', error)
      }
    }

    // Set up polling for real-time updates
    const pollUpdates = () => {
      if (isTauri) {
        const { invoke } = window.__TAURI__.tauri
        
        // Poll for status updates every 1 second
        const statusInterval = setInterval(async () => {
          try {
            const currentStatus = await invoke('get_status')
            updateStatus(currentStatus)
            
            // Only update stats when connected
            if (currentStatus === 'Connected') {
              await updateStats()
            }
          } catch (error) {
            console.error('Failed to get status:', error)
          }
        }, 1000) // 1 second interval

        // Clean up interval on component unmount
        return () => {
          clearInterval(statusInterval)
        }
      }
    }

    init()
    const cleanup = pollUpdates()
    
    return cleanup
  }, [])

  return (
    <div style={{
      background: 'linear-gradient(135deg, #1a2a6c, #2c3e50)',
      color: 'white',
      minHeight: '100vh',
      display: 'flex',
      flexDirection: 'column',
      justifyContent: 'center',
      alignItems: 'center',
      padding: '20px',
      fontFamily: "'Segoe UI', Tahoma, Geneva, Verdana, sans-serif"
    }}>
      <h1 style={{
        marginBottom: '25px',
        fontSize: '28px',
        color: '#4fc3f7',
        textShadow: '0 0 10px rgba(79, 195, 247, 0.5)'
      }}>🔒 Penum VPN</h1>
      
      <div style={{
        margin: '25px 0',
        padding: '15px',
        borderRadius: '10px',
        background: 'rgba(0, 0, 0, 0.3)',
        width: '100%',
        maxWidth: '350px'
      }}>
        <div id="status" style={{
          fontSize: '20px',
          fontWeight: 'bold',
          padding: '10px',
          borderRadius: '8px',
          marginBottom: '15px',
          textAlign: 'center',
          background: status === 'Disconnected' ? 'rgba(244, 67, 54, 0.2)' : 
                      status === 'Connecting' ? 'rgba(255, 193, 7, 0.2)' : 
                      'rgba(76, 175, 80, 0.2)',
          color: status === 'Disconnected' ? '#ffcdd2' : 
                 status === 'Connecting' ? '#ffecb3' : 
                 '#c8e6c9',
          border: status === 'Disconnected' ? '1px solid #f44336' : 
                  status === 'Connecting' ? '1px solid #ffc107' : 
                  '1px solid #4caf50'
        }}>
          {status}
        </div>
        
        <div style={{
          display: 'flex',
          justifyContent: 'space-around',
          marginTop: '20px'
        }}>
          <div style={{
            background: 'rgba(255, 255, 255, 0.1)',
            padding: '10px',
            borderRadius: '8px',
            width: '30%',
            textAlign: 'center'
          }}>
            <div>Relays</div>
            <div style={{
              fontSize: '18px',
              fontWeight: 'bold',
              color: '#4fc3f7',
              marginTop: '5px'
            }}>{relayCount}</div>
          </div>
          <div style={{
            background: 'rgba(255, 255, 255, 0.1)',
            padding: '10px',
            borderRadius: '8px',
            width: '30%',
            textAlign: 'center'
          }}>
            <div>Latency</div>
            <div style={{
              fontSize: '18px',
              fontWeight: 'bold',
              color: '#4fc3f7',
              marginTop: '5px'
            }}>{latency > 0 ? `${latency} ms` : '-'}</div>
          </div>
          <div style={{
            background: 'rgba(255, 255, 255, 0.1)',
            padding: '10px',
            borderRadius: '8px',
            width: '30%',
            textAlign: 'center'
          }}>
            <div>Location</div>
            <div style={{
              fontSize: '16px',
              fontWeight: 'bold',
              color: '#4fc3f7',
              marginTop: '5px'
            }}>{country || 'Unknown'}</div>
          </div>
        </div>
      </div>
      
      <div style={{
        display: 'flex',
        justifyContent: 'space-between',
        marginTop: '25px',
        width: '100%',
        maxWidth: '350px'
      }}>
        <button 
          id="connect" 
          onClick={connect} 
          disabled={status === 'Connected' || status === 'Connecting'}
          style={{
            padding: '12px 20px',
            border: 'none',
            borderRadius: '8px',
            fontSize: '16px',
            fontWeight: 'bold',
            cursor: status === 'Connected' || status === 'Connecting' ? 'not-allowed' : 'pointer',
            transition: 'all 0.3s ease',
            width: '48%',
            background: 'linear-gradient(to right, #4CAF50, #2E7D32)',
            color: 'white',
            opacity: status === 'Connected' || status === 'Connecting' ? 0.6 : 1
          }}
        >
          Connect
        </button>
        <button 
          id="disconnect" 
          onClick={disconnect} 
          disabled={status !== 'Connected'}
          style={{
            padding: '12px 20px',
            border: 'none',
            borderRadius: '8px',
            fontSize: '16px',
            fontWeight: 'bold',
            cursor: status !== 'Connected' ? 'not-allowed' : 'pointer',
            transition: 'all 0.3s ease',
            width: '48%',
            background: 'linear-gradient(to right, #F44336, #C62828)',
            color: 'white',
            opacity: status !== 'Connected' ? 0.6 : 1
          }}
        >
          Disconnect
        </button>
      </div>
      
      <div style={{
        marginTop: '25px',
        fontSize: '12px',
        color: '#aaa',
        textAlign: 'center'
      }}>
        This is a demonstration product<br />
        Anonymity provided by Penum network
      </div>
    </div>
  )
}