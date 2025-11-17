# Modbus TCP Server

A high-performance Modbus TCP server built with Tokio that supports reading and writing holding registers across all slave IDs and addresses.

## Features

- **Full Slave ID Support**: Handles all slave IDs from 0 to 255
- **Complete Address Range**: Supports holding register addresses from 0 to 65535
- **Supported Modbus Functions**:
  - `0x03` - Read Holding Registers
  - `0x06` - Write Single Register
  - `0x10` - Write Multiple Registers
- **Concurrent Connections**: Built on Tokio for efficient async I/O
- **Dynamic Storage**: Registers are stored on-demand using a HashMap structure
- **Logging**: Comprehensive logging with configurable log levels

## Storage Behavior

- Unwritten registers return `0` when read
- Each slave ID maintains its own independent register space
- Address validation ensures operations stay within the valid Modbus range (0-65535)

## Building

```bash
cargo build --release
```

## Running

```bash
# Run with default settings (0.0.0.0:5502)
RUST_LOG=info cargo run

# Run on a custom port
RUST_LOG=info cargo run -- --port 8502

# Run on a specific interface
RUST_LOG=info cargo run -- --bind 192.168.1.100 --port 5502

# Using environment variables
MODBUS_PORT=8502 MODBUS_BIND=0.0.0.0 RUST_LOG=info cargo run

# Run the release build
RUST_LOG=info ./target/release/modbus_server

# Show help
cargo run -- --help
```

By default, the server listens on `0.0.0.0:5502` (all interfaces, standard Modbus TCP port).

## Configuration Options

The server supports configuration via command-line arguments or environment variables:

| Option | Short | Environment Variable | Default | Description |
|--------|-------|---------------------|---------|-------------|
| `--port` | `-p` | `MODBUS_PORT` | `5502` | TCP port to listen on |
| `--bind` | `-b` | `MODBUS_BIND` | `0.0.0.0` | IP address to bind to |

Examples:
```bash
# Listen on all interfaces, port 5502 (default)
cargo run

# Listen on port 8080
cargo run -- -p 8080

# Listen only on localhost
cargo run -- --bind 127.0.0.1

# Using environment variables
export MODBUS_PORT=9502
export MODBUS_BIND=192.168.1.10
cargo run
```

## Testing

You can test the server using any Modbus client. The recommended tool is **modpoll** from https://www.modbusdriver.com/modpoll.html

### Using modpoll

Download modpoll from https://www.modbusdriver.com/modpoll.html for your platform (Windows, Linux, macOS).

**Basic Usage:**

```bash
# Read holding registers (function code 0x03)
# Read 5 holding registers from slave 1, starting at address 0
modpoll -m tcp -a 1 -r 0 -c 5 127.0.0.1

# Read 10 registers from slave 5, starting at address 100
modpoll -m tcp -a 5 -r 100 -c 10 127.0.0.1

# Write single register (function code 0x06)
# Write value 1234 to slave 1, address 50
modpoll -m tcp -a 1 -r 50 -c 1 -1 127.0.0.1 1234

# Write value 9999 to slave 10, address 200
modpoll -m tcp -a 10 -r 200 -1 127.0.0.1 9999

# Write multiple registers (function code 0x10)
# Write values [10, 20, 30, 40, 50] to slave 3, starting at address 100
modpoll -m tcp -a 3 -r 100 127.0.0.1 10 20 30 40 50

# Write multiple values to slave 7, starting at address 1000
modpoll -m tcp -a 7 -r 1000 127.0.0.1 111 222 333 444 555 666

# Continuous polling (default behavior without -1 flag)
# Poll 4 registers from slave 2, address 0, every 1 second
modpoll -m tcp -a 2 -r 0 -c 4 -t 4 127.0.0.1
```

**Common modpoll Options:**

- `-m tcp` - Modbus TCP mode
- `-a <slave>` - Slave ID (0-255)
- `-r <addr>` - Starting register address (0-65535)
- `-c <count>` - Number of registers to read (default: 1)
- `-t 4` - Register type: holding register (4:Holding Register)
- `-1` - Single poll mode (write once and exit)
- `-o <timeout>` - Timeout in seconds (default: 1)
- `-p <port>` - TCP port (default: 502, you'll need 5502 for this server)

**Examples with custom port:**

```bash
# If running on port 5502 instead of standard 502
modpoll -m tcp -a 1 -r 0 -c 5 -p 5502 127.0.0.1

# Write to port 5502
modpoll -m tcp -a 1 -r 100 -p 5502 -1 127.0.0.1 42
```

**Testing different slave IDs:**

```bash
# Write to slave 0, address 0
modpoll -m tcp -a 0 -r 0 -p 5502 -1 127.0.0.1 100

# Read from slave 255, address 65535 (maximum values)
modpoll -m tcp -a 255 -r 65535 -c 1 -p 5502 127.0.0.1
```

### Using Python (pymodbus)

Alternatively, you can use pymodbus:

```python
from pymodbus.client import ModbusTcpClient

# Connect to the server
client = ModbusTcpClient('127.0.0.1', port=5502)
client.connect()

# Write to slave 1, address 100
client.write_register(100, 42, slave=1)

# Read from slave 1, address 100
result = client.read_holding_registers(100, 1, slave=1)
print(result.registers)  # Output: [42]

# Write multiple registers to slave 5, starting at address 200
client.write_registers(200, [10, 20, 30, 40], slave=5)

# Read multiple registers from slave 5, starting at address 200
result = client.read_holding_registers(200, 4, slave=5)
print(result.registers)  # Output: [10, 20, 30, 40]

client.close()
```

## Architecture

The server uses a nested HashMap structure for storage:

```
HashMap<u8, HashMap<u16, u16>>
  ^       ^       ^      ^
  |       |       |      └─ Register value (16-bit)
  |       |       └──────── Register address (0-65535)
  |       └──────────────── Registers for a slave
  └──────────────────────── Slave ID (0-255)
```

Thread-safe access is ensured using `Arc<Mutex<>>` for concurrent client connections.

## Dependencies

- `tokio` (v1.42) - Async runtime
- `tokio-modbus` (v0.17.0) - Modbus protocol implementation
- `log` (v0.4) - Logging facade
- `env_logger` (v0.11) - Logger implementation
- `clap` (v4.5) - Command-line argument parser

## License

This project is licensed under the MIT License. See below for details:

```
MIT License

Copyright (c) 2025

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
