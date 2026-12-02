use super::is_valid_log_system_name::is_valid_log_system_name;
use crate::error::ParsedTelecommandErr;

pub fn set_log_system_file_logging_enabled(args: &str) -> Result<(), ParsedTelecommandErr> {
    let (system_name, enabled_value) = args
        .split_once(',')
        .ok_or(ParsedTelecommandErr::MissingArgument(1))?;

    if !is_valid_log_system_name(system_name) {
        return Err(ParsedTelecommandErr::InvalidArgumentValue(0));
    }

    let (actual_type, rest) = enabled_value
        .trim()
        .split_once('(')
        .ok_or(ParsedTelecommandErr::InvalidArgumentType(1))?;

    if actual_type != "bool" {
        return Err(ParsedTelecommandErr::InvalidArgumentType(1));
    }

    let enabled = rest
        .strip_suffix(')')
        .ok_or(ParsedTelecommandErr::InvalidArgumentValue(1))?;

    match enabled {
        "true" | "false" => Ok(()),
        _ => Err(ParsedTelecommandErr::InvalidArgumentValue(1)),
    }
}
