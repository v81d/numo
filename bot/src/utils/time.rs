pub fn seconds_to_hms_string(seconds: u64) -> String {
    [
        (seconds / 3600, "hour"),
        ((seconds % 3600) / 60, "minute"),
        (seconds % 60, "second"),
    ]
    .iter()
    .filter(|(value, _)| *value > 0)
    .map(|(value, unit)| format!("{value} {unit}{}", if *value == 1 { "" } else { "s" }))
    .collect::<Vec<_>>()
    .join(" ")
}
