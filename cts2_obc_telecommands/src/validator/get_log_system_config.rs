use super::is_valid_log_system_name::is_valid_log_system_name;
use crate::error::ParsedTelecommandErr;

pub fn get_log_system_config(args: &str) -> Result<(), ParsedTelecommandErr> {
    if !is_valid_log_system_name(args) {
        return Err(ParsedTelecommandErr::InvalidArgumentValue(0));
    }

    Ok(())
}
