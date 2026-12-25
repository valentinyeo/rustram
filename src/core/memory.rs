#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MemoryStatus {
    pub total_bytes: u64,
    pub avail_bytes: u64,
}

impl MemoryStatus {
    pub fn used_bytes(self) -> u64 {
        self.total_bytes.saturating_sub(self.avail_bytes)
    }

    pub fn percent(self) -> u32 {
        if self.total_bytes == 0 {
            return 0;
        }
        ((self.used_bytes() as u128 * 100) / self.total_bytes as u128).min(100) as u32
    }

    pub fn used_gb(self) -> f64 {
        self.used_bytes() as f64 / (1024.0 * 1024.0 * 1024.0)
    }

    pub fn total_gb(self) -> f64 {
        self.total_bytes as f64 / (1024.0 * 1024.0 * 1024.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PollSchedule {
    PopupVisible,
    HiddenAc,
    HiddenBattery,
    DisplayOff,
}

impl PollSchedule {
    pub fn resolve(display_off: bool, popup_visible: bool, on_battery: bool) -> Self {
        if display_off {
            Self::DisplayOff
        } else if popup_visible {
            Self::PopupVisible
        } else if on_battery {
            Self::HiddenBattery
        } else {
            Self::HiddenAc
        }
    }

    pub fn interval_ms(self) -> Option<(u32, Option<u32>)> {
        match self {
            Self::PopupVisible => Some((3_000, None)),
            Self::HiddenAc => Some((15_000, Some(2_000))),
            Self::HiddenBattery => Some((60_000, Some(2_000))),
            Self::DisplayOff => None,
        }
    }
}

pub fn build_lookup_url(name: &str) -> String {
    let mut encoded = String::with_capacity(name.len());
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            encoded.push(b as char);
        } else if b == b' ' {
            encoded.push('+');
        } else {
            encoded.push_str(&format!("%{b:02X}"));
        }
    }
    format!("https://www.google.com/search?q=what+is+{encoded}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_status_saturates_safely() {
        let m = MemoryStatus {
            total_bytes: 16 * 1024 * 1024 * 1024,
            avail_bytes: 4 * 1024 * 1024 * 1024,
        };
        assert_eq!(m.percent(), 75);
        assert_eq!(
            MemoryStatus {
                total_bytes: 100,
                avail_bytes: 200
            }
            .used_bytes(),
            0
        );
    }

    #[test]
    fn lookup_url_encodes_spaces_and_specials() {
        assert_eq!(
            build_lookup_url("Microsoft Edge & Co"),
            "https://www.google.com/search?q=what+is+Microsoft+Edge+%26+Co"
        );
    }
}
