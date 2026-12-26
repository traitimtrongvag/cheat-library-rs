//! Re-exports `obfany`'s compile-time obfuscation macros.
//!
//! Inline `obfstr!` results are temporary; use its block form to bind a string
//! for use after the current statement.

pub use crate::with_obfstr;
pub use obfany::{obfnum, obfstr};

/// Runs a block with an obfuscated string decoded into a stack buffer.
///
/// The buffer is sized in UTF-8 bytes, which is exactly what `obfstr!` writes;
/// no NUL terminator is needed for the returned `&str`.
///
/// The callback result is returned, but cannot borrow the local buffer:
///
/// ```compile_fail
/// use cheat_library_rs::includes::tools::obfuscation::with_obfstr;
///
/// fn escaped() -> &'static str {
///     with_obfstr!("temporary", |name| name)
/// }
/// ```
#[macro_export]
macro_rules! with_obfstr {
    ($value:literal, |$name:ident| $body:expr) => {{
        let mut __with_obfstr_buffer = [0u8; $value.len()];
        let $name = $crate::includes::tools::obfuscation::obfstr!(
            __with_obfstr_buffer <- $value
        );
        $body
    }};
}

#[cfg(test)]
mod tests {
    use crate::includes::tools::obfuscation::*;

    #[test]
    fn obfstr_expression_decodes_within_its_statement() {
        assert_eq!(obfstr!("libil2cpp.so"), "libil2cpp.so");
    }

    #[test]
    fn obfstr_block_form_binds_a_local_string() {
        obfstr! {
            let library_name = "libil2cpp.so";
        }
        assert_eq!(library_name, "libil2cpp.so");
    }

    #[test]
    fn obfnum_supports_usize_and_integer_types() {
        assert_eq!(obfnum!(usize, 0x123456), 0x123456usize);
        assert_eq!(obfnum!(u32, 0x123456), 0x123456u32);
        assert_eq!(obfnum!(i64, -123), -123i64);
    }

    #[test]
    fn with_obfstr_decodes_ascii_and_returns_the_callback_result() {
        let result = with_obfstr!("libil2cpp.so", |name| {
            assert_eq!(name, "libil2cpp.so");
            name.len()
        });

        assert_eq!(result, 12);
    }

    #[test]
    fn with_obfstr_sizes_utf8_by_bytes() {
        let (decoded, byte_len) = with_obfstr!("café 🌍", |name| (name.to_owned(), name.len()));

        assert_eq!(decoded, "café 🌍");
        assert_eq!(byte_len, decoded.len());
        assert_ne!(byte_len, decoded.chars().count());
    }

    #[test]
    fn with_obfstr_supports_independent_invocations() {
        let first = with_obfstr!("first", |name| name.to_owned());
        let second = with_obfstr!("second", |name| format!("{name}!"));

        assert_eq!(first, "first");
        assert_eq!(second, "second!");
    }
}
