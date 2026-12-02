use super::is_valid_log_system_name::is_valid_log_system_name;
use crate::error::ParsedTelecommandErr;

pub fn set_log_system_severity_mask(args: &str) -> Result<(), ParsedTelecommandErr> {
    let (system_name, mask_value) = args
        .split_once(',')
        .ok_or(ParsedTelecommandErr::MissingArgument(1))?;

    if !is_valid_log_system_name(system_name) {
        return Err(ParsedTelecommandErr::InvalidArgumentValue(0));
    }

    let (actual_type, rest) = mask_value
        .trim()
        .split_once('(')
        .ok_or(ParsedTelecommandErr::InvalidArgumentType(1))?;

    if actual_type != "u32" {
        return Err(ParsedTelecommandErr::InvalidArgumentType(1));
    }

    let value = rest
        .strip_suffix(')')
        .ok_or(ParsedTelecommandErr::InvalidArgumentValue(1))?;

    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParsedTelecommandErr::InvalidArgumentValue(1));
    }

    let mask = value
        .parse::<u32>()
        .map_err(|_| ParsedTelecommandErr::InvalidArgumentRange(1))?;

    if mask & !0b11111 != 0 {
        return Err(ParsedTelecommandErr::InvalidArgumentRange(1));
    }

    Ok(())
}
