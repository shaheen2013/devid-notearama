use std::net::{AddrParseError, IpAddr, SocketAddr};
use std::env;
use std::io::Cursor;

use tokio::net::lookup_host;
use tokio_util::io::ReaderStream;

use crate::error::NotearamaWebError;

// STRUCTS ////////////////////////////////////////////////////////////////////////////////////////

#[derive(Debug, Clone)]
pub struct ClamavSocket {
  pub chunk_size: usize,
  pub socket: SocketAddr,
}

///////////////////////////////////////////////////////////////////////////////////////////////////

// IMPL ///////////////////////////////////////////////////////////////////////////////////////////

impl ClamavSocket {
  pub async fn new() -> Result<Self, NotearamaWebError> {
    let port: u16 = env::var("CLAMAV_PORT").expect("CLAMAV_PORT not found in environment.").parse().unwrap();
    let host: String = env::var("CLAMAV_DOMAIN").expect("CLAMAV_DOMAIN not found in environment.");
    let chunk_size: usize = env::var("CLAMAV_CHUNK_SIZE").expect("CLAMAV_CHUNK_SIZE not found in environment.").parse().unwrap();

    let addr_res: Result<IpAddr, AddrParseError> = host.parse();
    let socket: SocketAddr = match addr_res {
        Ok(addr) => SocketAddr::new(addr, port),
        Err(_) => {
            let addr_iter = lookup_host((host, port)).await.unwrap();
            addr_iter
                .into_iter()
                .next()
                .expect("DNS lookup failed.")
        },
    };

    Ok(ClamavSocket {
        chunk_size,
        socket,
    })
  }

  pub fn get_lazy_tcp_connection(&self) -> clamav_client::tokio::Tcp<SocketAddr> {
    clamav_client::tokio::Tcp{ host_address: self.socket }
  }

  pub async fn test_connectivity(&self) -> Result<(), NotearamaWebError> {
    let clamd_tcp = self.get_lazy_tcp_connection();
    
    match clamav_client::tokio::ping(clamd_tcp).await {
      Ok(_) => {
        println!("✅ ClamAV connectivity test passed - service is reachable at {}", self.socket);
        Ok(())
      },
      Err(e) => {
        let error_msg = format!("❌ ClamAV connectivity test failed - service is unreachable at {}: {}", self.socket, e);
        eprintln!("{}", error_msg);
        Err(NotearamaWebError::ActixServer(error_msg))
      }
    }
  }

  pub async fn scan_file_data(&self, data: &[u8]) -> Result<bool, NotearamaWebError> {
    // Setup for clamd connection
    let clamd_tcp = self.get_lazy_tcp_connection();

    // Prepare file data for the scan!
    let cursor = Cursor::new(data);
    let byte_stream = ReaderStream::new(cursor);

    if let Err(e) = clamav_client::tokio::ping(clamd_tcp).await {
      return Err(NotearamaWebError::ActixServer(format!("Clamav is unreachable: {}", e.to_string())));
    };

    let scan_res = clamav_client::tokio::scan_stream(byte_stream, clamd_tcp, Some(self.chunk_size)).await?;
    let scan_string = String::from_utf8_lossy(&scan_res);

    if scan_string.contains("OK") && !scan_string.contains("FOUND") {
        Ok(true)
    } else {
        Ok(false)
    }
  }
}

///////////////////////////////////////////////////////////////////////////////////////////////////