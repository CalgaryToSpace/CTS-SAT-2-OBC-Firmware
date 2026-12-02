pub fn is_valid_log_system_name(value: &str) -> bool {
    matches!(
        value.trim(),
        "OBC"
            | "UHF_RADIO"
            | "UHF"
            | "UMBILICAL"
            | "UMBILICAL_UART"
            | "GNSS"
            | "MPI"
            | "EPS"
            | "BOOM"
            | "ADCS"
            | "LFS"
            | "FLASH"
            | "ANTENNA_DEPLOY"
            | "ANTS"
            | "LOG"
            | "TELECOMMAND"
            | "UNIT_TEST"
            | "TEST"
            | "UNKNOWN"
    )
}
