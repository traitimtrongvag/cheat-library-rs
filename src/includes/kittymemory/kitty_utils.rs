use std::fmt::Write;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HexError {
    InvalidInput,
    AllocationFailed,
}

impl std::fmt::Display for HexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInput => f.write_str("invalid hexadecimal string"),
            Self::AllocationFailed => f.write_str("unable to allocate hexadecimal output"),
        }
    }
}

impl std::error::Error for HexError {}

pub fn trim_string(value: &mut String) {
    value.retain(|character| !character.is_ascii_whitespace());
}

pub fn validate_hex_string(hex: &mut String) -> bool {
    if hex.is_empty() {
        return false;
    }

    if hex.starts_with("0x") {
        hex.drain(..2);
    }
    trim_string(hex);

    hex.len() >= 2 && hex.len() % 2 == 0 && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub fn to_hex(data: &[u8]) -> String {
    let Some(capacity) = data.len().checked_mul(2) else {
        return String::new();
    };
    let mut output = String::new();
    if output.try_reserve_exact(capacity).is_err() {
        return String::new();
    }
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for &byte in data {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}

pub fn try_from_hex(hex: &str) -> Result<Vec<u8>, HexError> {
    let mut normalized = String::new();
    normalized
        .try_reserve_exact(hex.len())
        .map_err(|_| HexError::AllocationFailed)?;
    normalized.push_str(hex);
    if !validate_hex_string(&mut normalized) {
        return Err(HexError::InvalidInput);
    }
    let bytes = normalized.as_bytes();
    let mut output = Vec::new();
    output
        .try_reserve_exact(bytes.len() / 2)
        .map_err(|_| HexError::AllocationFailed)?;

    for pair in bytes.chunks_exact(2) {
        let high = (pair[0] as char)
            .to_digit(16)
            .ok_or(HexError::InvalidInput)?;
        let low = (pair[1] as char)
            .to_digit(16)
            .ok_or(HexError::InvalidInput)?;
        output.push(((high << 4) | low) as u8);
    }
    Ok(output)
}

/// Compatibility helper; malformed input produces an empty vector.
pub fn from_hex(hex: &str) -> Vec<u8> {
    try_from_hex(hex).unwrap_or_default()
}

pub fn hex_dump(data: &[u8], row_size: usize, show_ascii: bool) -> String {
    if data.is_empty() || row_size == 0 {
        return String::new();
    }

    let mut output = String::new();
    for (row, chunk) in data.chunks(row_size).enumerate() {
        let offset = row.saturating_mul(row_size);
        let _ = write!(&mut output, "{offset:08X}: ");
        for byte in chunk {
            let _ = write!(&mut output, "{byte:02X} ");
        }
        for _ in chunk.len()..row_size {
            output.push_str("   ");
        }
        if show_ascii {
            output.push(' ');
            for &byte in chunk {
                output.push(if byte.is_ascii_graphic() || byte == b' ' {
                    byte as char
                } else {
                    '.'
                });
            }
        }
        output.push('\n');
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_conversion_handles_prefix_whitespace_and_invalid_input() {
        let mut input = "0xA0 ff\t01".to_owned();
        assert!(validate_hex_string(&mut input));
        assert_eq!(input, "A0ff01");
        assert_eq!(try_from_hex("0xA0 ff\t01").unwrap(), [0xa0, 0xff, 0x01]);
        assert_eq!(to_hex(&[0xa0, 0xff, 0x01]), "a0ff01");
        assert!(try_from_hex("0x").is_err());
        assert!(try_from_hex("0g").is_err());
        assert!(try_from_hex("abc").is_err());
        assert!(from_hex("0g").is_empty());
    }

    #[test]
    fn hex_dump_handles_empty_input_and_zero_row_size() {
        assert!(hex_dump(&[], 8, true).is_empty());
        assert!(hex_dump(&[1, 2], 0, true).is_empty());
        assert_eq!(hex_dump(&[0x41, 0], 4, true), "00000000: 41 00        A.\n");
    }
}
