use super::is_valid_log_sink_name::is_valid_log_sink_name;
use crate::error::ParsedTelecommandErr;

pub fn get_log_sink_config(args: &str) -> Result<(), ParsedTelecommandErr> {
    if !is_valid_log_sink_name(args) {
        return Err(ParsedTelecommandErr::InvalidArgumentValue(0));
    }

    Ok(())
}
