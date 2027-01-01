use std::fmt;

pub(crate) const MAX_CONFIG_BYTES: usize = 4096;
const MAX_PROCESS_NAME_BYTES: usize = 256;

/// Exact process-name allowlist loaded from the module's `processes.conf`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ZygiskProcessFilter {
    primary: String,
    secondary: Vec<String>,
}

/// Invalid or missing process selection configuration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProcessFilterError {
    ConfigTooLarge,
    MissingPrimary,
    DuplicatePrimary,
    InvalidLine(usize),
    InvalidProcessName(usize),
}

impl fmt::Display for ProcessFilterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConfigTooLarge => formatter.write_str("process configuration is too large"),
            Self::MissingPrimary => formatter.write_str("primary process is not configured"),
            Self::DuplicatePrimary => {
                formatter.write_str("primary process is configured more than once")
            }
            Self::InvalidLine(line) => {
                write!(formatter, "invalid process configuration line {line}")
            }
            Self::InvalidProcessName(line) => {
                write!(
                    formatter,
                    "invalid process name on configuration line {line}"
                )
            }
        }
    }
}

impl std::error::Error for ProcessFilterError {}

impl ZygiskProcessFilter {
    /// Parse `primary=<name>` and optional repeated `secondary=<name>` lines.
    ///
    /// Blank lines and lines beginning with `#` are ignored. Names use only
    /// Android-friendly ASCII letters, digits, `.`, `_`, `-`, `:`, and `$`.
    pub fn parse(config: &str) -> Result<Self, ProcessFilterError> {
        if config.len() > MAX_CONFIG_BYTES {
            return Err(ProcessFilterError::ConfigTooLarge);
        }

        let mut primary = None;
        let mut secondary = Vec::new();

        for (index, raw_line) in config.lines().enumerate() {
            let line_number = index + 1;
            let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let Some((key, name)) = line.split_once('=') else {
                return Err(ProcessFilterError::InvalidLine(line_number));
            };
            if !valid_process_name(name) {
                return Err(ProcessFilterError::InvalidProcessName(line_number));
            }

            match key {
                "primary" if primary.is_none() => primary = Some(name.to_owned()),
                "primary" => return Err(ProcessFilterError::DuplicatePrimary),
                "secondary" => secondary.push(name.to_owned()),
                _ => return Err(ProcessFilterError::InvalidLine(line_number)),
            }
        }

        let primary = primary.ok_or(ProcessFilterError::MissingPrimary)?;
        Ok(Self { primary, secondary })
    }

    /// Return true only for the configured primary or a configured secondary.
    pub fn matches(&self, process_name: &str) -> bool {
        valid_process_name(process_name)
            && (self.primary == process_name
                || self
                    .secondary
                    .iter()
                    .any(|secondary| secondary == process_name))
    }
}

pub(crate) fn valid_process_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_PROCESS_NAME_BYTES
        && name.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-' | b':' | b'$')
        })
}

#[cfg(test)]
mod tests {
    use super::{ProcessFilterError, ZygiskProcessFilter, MAX_CONFIG_BYTES};

    #[test]
    fn matches_primary_and_secondaries_exactly() {
        let filter = ZygiskProcessFilter::parse(
            "# app processes\nprimary=example.app\nsecondary=example.app:worker\n",
        )
        .unwrap();

        assert!(filter.matches("example.app"));
        assert!(filter.matches("example.app:worker"));
        assert!(!filter.matches("example.app:other"));
        assert!(!filter.matches("prefix.example.app"));
        assert!(!filter.matches("example.app.extra"));
    }

    #[test]
    fn missing_or_empty_configuration_is_denied() {
        assert_eq!(
            ZygiskProcessFilter::parse("").unwrap_err(),
            ProcessFilterError::MissingPrimary
        );
        assert_eq!(
            ZygiskProcessFilter::parse("# no selected process\n").unwrap_err(),
            ProcessFilterError::MissingPrimary
        );
    }

    #[test]
    fn malformed_configuration_fails_closed() {
        assert_eq!(
            ZygiskProcessFilter::parse("secondary=example.app:worker").unwrap_err(),
            ProcessFilterError::MissingPrimary
        );
        assert_eq!(
            ZygiskProcessFilter::parse("primary=example.app\nprimary=example.other").unwrap_err(),
            ProcessFilterError::DuplicatePrimary
        );
        assert_eq!(
            ZygiskProcessFilter::parse("primary=example.app\nother=example.app").unwrap_err(),
            ProcessFilterError::InvalidLine(2)
        );
        assert_eq!(
            ZygiskProcessFilter::parse("primary=example.app\nsecondary=example app").unwrap_err(),
            ProcessFilterError::InvalidProcessName(2)
        );
    }

    #[test]
    fn unavailable_or_invalid_process_names_never_match() {
        let filter = ZygiskProcessFilter::parse("primary=example.app").unwrap();

        assert!(!filter.matches(""));
        assert!(!filter.matches("example.app "));
        assert!(!filter.matches("example/app"));
        assert!(!filter.matches(&"a".repeat(257)));
    }

    #[test]
    fn oversized_configuration_is_rejected() {
        let config = format!("primary=example.app\n#{}", "x".repeat(MAX_CONFIG_BYTES));
        assert_eq!(
            ZygiskProcessFilter::parse(&config).unwrap_err(),
            ProcessFilterError::ConfigTooLarge
        );
    }
}
