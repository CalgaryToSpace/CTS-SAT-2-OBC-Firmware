use crate::{error::ExecuteCommandErr, umbilical_uart::send_umbilical_uart};

pub fn run_hello_world_telecommand(_args: &str) -> Result<(), ExecuteCommandErr> {
    send_umbilical_uart(b"HELLO WORLD\r\n");

    Ok(())
}

pub fn run_hello_toan_telecommand(_args: &str) -> Result<(), ExecuteCommandErr> {
    send_umbilical_uart(b"Hello, my name is Toan\r\n");

    Ok(())
}
