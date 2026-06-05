use std::time::Duration;

/// Dakikayı saniyeye çevirir.
pub fn minutes_to_seconds(minutes: u32) -> u32 {
    minutes * 60
}

/// Saniyeyi (dakika, saniye) çiftine çevirir.
pub fn seconds_to_min_sec(total_seconds: u32) -> (u32, u32) {
    (total_seconds / 60, total_seconds % 60)
}

/// Saniyeden `Duration` oluşturur.
pub fn seconds_to_duration(seconds: u32) -> Duration {
    Duration::from_secs(seconds as u64)
}

/// Kalan süreyi "MM:SS" formatında döndürür.
pub fn format_remaining(total_seconds: u32) -> String {
    let (dk, sn) = seconds_to_min_sec(total_seconds);
    format!("{:02}:{:02}", dk, sn)
}
