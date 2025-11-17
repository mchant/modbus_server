mod args;
mod modbus_server;

use args::Args;
use clap::Parser;
use log::info;
use modbus_server::ModbusService;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tokio_modbus::server::tcp::{Server, accept_tcp_connection};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    let args = Args::parse();
    let socket_addr: SocketAddr = format!("{}:{}", args.bind, args.port).parse()?;

    info!("Starting Modbus TCP server on {}", socket_addr);
    info!("Supports:");
    info!("  - Slave IDs: 0-255");
    info!("  - Holding Register Addresses: 0-65535");
    info!(
        "  - Functions: Read Holding Registers (0x03), Write Single Register (0x06), Write Multiple Registers (0x10)"
    );

    let listener = TcpListener::bind(socket_addr).await?;
    let server = Server::new(listener);

    // Create a single shared service instance that persists across all connections
    let shared_service = ModbusService::new();

    let on_connected = move |stream, socket_addr| {
        let service = shared_service.clone();
        async move {
            let new_service = move |_socket_addr| Ok(Some(service.clone()));
            accept_tcp_connection(stream, socket_addr, new_service)
        }
    };

    let on_process_error = |err| {
        eprintln!("Process error: {}", err);
    };

    server.serve(&on_connected, on_process_error).await?;

    Ok(())
}
