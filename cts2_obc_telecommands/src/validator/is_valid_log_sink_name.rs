pub fn is_valid_log_sink_name(value: &str) -> bool {
    matches!(
        value.trim(),
        "UHF_RADIO" | "UHF" | "FILE" | "UMBILICAL" | "UMBILICAL_UART"
    )
}
