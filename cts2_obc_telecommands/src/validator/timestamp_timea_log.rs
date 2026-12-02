use crate::error::ParsedTelecommandErr;

pub fn timestamp_timea_log(args: &str) -> Result<(), ParsedTelecommandErr> {
    if args.is_empty() {
        return Err(ParsedTelecommandErr::MissingArgument(0));
    }

    let mut tokens = [""; 22];
    let mut timea_iterator = args.split([',', ';', '*']);

    // Extract exactly 22 tokens from the input
    for slot in tokens.iter_mut() {
        if let Some(mut token_entry) = timea_iterator.next() {
            if token_entry.starts_with('"') {
                token_entry = &token_entry[1..];
            }
            if token_entry.ends_with('"') {
                token_entry = &token_entry[..token_entry.len() - 1];
            }

            *slot = token_entry;
        } else {
            // Return error if number of tokens is less than what's expected
            return Err(ParsedTelecommandErr::InvalidCommandFormat);
        }
    }

    // Fail if there are more than 22 elements
    if timea_iterator.next().is_some() {
        return Err(ParsedTelecommandErr::InvalidCommandFormat);
    }

    // Validate that the date/time indices (14 through 19) consist entirely of digits
    let year: i32 = tokens[14]
        .parse()
        .map_err(|_| ParsedTelecommandErr::InvalidArgumentType(14))?;

    let month: i32 = tokens[15]
        .parse()
        .map_err(|_| ParsedTelecommandErr::InvalidArgumentType(15))?;

    let day: i32 = tokens[16]
        .parse()
        .map_err(|_| ParsedTelecommandErr::InvalidArgumentType(16))?;

    let hour: i32 = tokens[17]
        .parse()
        .map_err(|_| ParsedTelecommandErr::InvalidArgumentType(17))?;

    let minute: i32 = tokens[18]
        .parse()
        .map_err(|_| ParsedTelecommandErr::InvalidArgumentType(18))?;

    let millisecond: i32 = tokens[19]
        .parse()
        .map_err(|_| ParsedTelecommandErr::InvalidArgumentType(19))?;

    // Validate that all time fields are within their respective ranges
    if !(1..=12).contains(&month) {
        return Err(ParsedTelecommandErr::InvalidArgumentValue(15));
    }

    if !(0..=23).contains(&hour) {
        return Err(ParsedTelecommandErr::InvalidArgumentValue(17));
    }

    if !(0..=59).contains(&minute) {
        return Err(ParsedTelecommandErr::InvalidArgumentValue(18));
    }

    if !(0..=59999).contains(&millisecond) {
        return Err(ParsedTelecommandErr::InvalidArgumentValue(19));
    }

    // Validate days based on the specific month (accounting for leap years)
    let is_leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
    let max_days = match month {
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap {
                29
            } else {
                28
            }
        }
        _ => 31,
    };

    if day < 1 || day > max_days {
        return Err(ParsedTelecommandErr::InvalidArgumentValue(16));
    }

    // 6. Validate the UTC status string at index 20
    if tokens[20] != "VALID" {
        return Err(ParsedTelecommandErr::InvalidArgumentValue(20));
    }

    Ok(())
}
