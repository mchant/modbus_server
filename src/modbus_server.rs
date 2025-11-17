use log::{info, warn};
use std::collections::HashMap;
use std::future;
use std::sync::{Arc, Mutex};
use tokio_modbus::prelude::*;

type RegisterStorage = Arc<Mutex<HashMap<u8, HashMap<u16, u16>>>>;

#[derive(Clone)]
pub struct ModbusService {
    storage: RegisterStorage,
}

impl ModbusService {
    pub fn new() -> Self {
        Self {
            storage: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn read_holding_registers(
        &self,
        slave_id: u8,
        addr: u16,
        cnt: u16,
    ) -> Result<Vec<u16>, ExceptionCode> {
        let storage = self.storage.lock().unwrap();

        info!(
            "Reading {} holding registers from slave {} starting at address {}",
            cnt, slave_id, addr
        );

        // Check if address range is valid (Modbus addresses are 0-65535)
        if addr as u32 + cnt as u32 > 65536 {
            warn!("Invalid address range: addr={}, cnt={}", addr, cnt);
            return Err(ExceptionCode::IllegalDataAddress);
        }

        let mut values = Vec::with_capacity(cnt as usize);

        // Get the slave's register map, or use empty if slave doesn't exist
        let slave_registers = storage.get(&slave_id);

        for i in 0..cnt {
            let current_addr = addr.wrapping_add(i);
            // Return 0 for unwritten registers
            let value = slave_registers
                .and_then(|regs| regs.get(&current_addr))
                .copied()
                .unwrap_or(0);
            values.push(value);
        }

        Ok(values)
    }

    fn write_single_register(&self, slave_id: u8, addr: u16, value: u16) -> Result<(), ExceptionCode> {
        let mut storage = self.storage.lock().unwrap();

        info!(
            "Writing value {} to slave {} address {}",
            value, slave_id, addr
        );

        storage
            .entry(slave_id)
            .or_insert_with(HashMap::new)
            .insert(addr, value);

        Ok(())
    }

    fn write_multiple_registers(
        &self,
        slave_id: u8,
        addr: u16,
        values: &[u16],
    ) -> Result<(), ExceptionCode> {
        let mut storage = self.storage.lock().unwrap();

        info!(
            "Writing {} registers to slave {} starting at address {}",
            values.len(),
            slave_id,
            addr
        );

        // Check if address range is valid
        if addr as u32 + values.len() as u32 > 65536 {
            warn!("Invalid address range: addr={}, cnt={}", addr, values.len());
            return Err(ExceptionCode::IllegalDataAddress);
        }

        let slave_registers = storage.entry(slave_id).or_insert_with(HashMap::new);

        for (i, &value) in values.iter().enumerate() {
            let current_addr = addr.wrapping_add(i as u16);
            slave_registers.insert(current_addr, value);
        }

        Ok(())
    }
}

impl tokio_modbus::server::Service for ModbusService {
    type Request = SlaveRequest<'static>;
    type Response = Response;
    type Exception = ExceptionCode;
    type Future = future::Ready<Result<Self::Response, Self::Exception>>;

    fn call(&self, req: Self::Request) -> Self::Future {
        let slave_id = req.slave;

        let res = match req.request {
            Request::ReadHoldingRegisters(addr, cnt) => self
                .read_holding_registers(slave_id, addr, cnt)
                .map(Response::ReadHoldingRegisters),
            Request::WriteSingleRegister(addr, value) => self
                .write_single_register(slave_id, addr, value)
                .map(|_| Response::WriteSingleRegister(addr, value)),
            Request::WriteMultipleRegisters(addr, ref values) => {
                let cnt = values.len() as u16;
                self.write_multiple_registers(slave_id, addr, values)
                    .map(|_| Response::WriteMultipleRegisters(addr, cnt))
            }
            _ => {
                warn!("Unsupported function code in request: {:?}", req.request);
                Err(ExceptionCode::IllegalFunction)
            }
        };

        future::ready(res)
    }
}
