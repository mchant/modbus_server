use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "modbus_server")]
#[command(about = "A Modbus TCP server supporting all slave IDs and register addresses", long_about = None)]
pub struct Args {
    /// Port to listen on
    #[arg(short, long, env = "MODBUS_PORT", default_value_t = 5502)]
    pub port: u16,

    /// Bind address (defaults to 0.0.0.0 for all interfaces)
    #[arg(short, long, env = "MODBUS_BIND", default_value = "0.0.0.0")]
    pub bind: String,
}
