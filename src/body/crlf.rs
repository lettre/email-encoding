//! Conversion of the line endings of a text body to CRLF.

use core::fmt::{self, Write};

/// Write `s` with every line of it ending in CRLF.
///
/// A line feed that doesn't come after a carriage return gets one. A
/// carriage return that isn't followed by a line feed is left as it is:
/// it's not the end of a line.
///
/// The time it takes grows with the length of `s`, however many lines
/// it has.
///
/// # Examples
///
/// ```rust
/// # fn main() -> core::fmt::Result {
/// let input = "Hello\nWorld\r\n\nBye";
///
/// let mut output = String::with_capacity(email_encoding::body::crlf::encoded_len(input));
/// email_encoding::body::crlf::encode(input, &mut output)?;
/// assert_eq!(output, "Hello\r\nWorld\r\n\r\nBye");
/// # Ok(())
/// # }
/// ```
pub fn encode(s: &str, w: &mut dyn Write) -> fmt::Result {
    let mut written = 0;
    for lf in bare_line_feeds(s) {
        w.write_str(&s[written..lf])?;
        w.write_str("\r\n")?;
        written = lf + 1;
    }
    w.write_str(&s[written..])
}

/// Predict how many bytes [`encode`] is going to write for `s`.
///
/// When it's the length of `s`, every line of it already ends in CRLF and
/// there is nothing to convert.
///
/// # Examples
///
/// ```rust
/// use email_encoding::body::crlf::encoded_len;
///
/// assert_eq!(encoded_len("Hello\r\nWorld\r\n"), 14);
/// assert_eq!(encoded_len("Hello\nWorld\n"), 14);
/// ```
pub fn encoded_len(s: &str) -> usize {
    s.len() + bare_line_feeds(s).count()
}

/// Where the line feeds that don't come after a carriage return are in `s`
fn bare_line_feeds(s: &str) -> impl Iterator<Item = usize> + '_ {
    let bytes = s.as_bytes();
    memchr::memchr_iter(b'\n', bytes).filter(move |&i| i == 0 || bytes[i - 1] != b'\r')
}

#[cfg(test)]
mod tests {
    use alloc::string::String;

    use pretty_assertions::assert_eq;

    use super::*;

    fn encoded(s: &str) -> String {
        let mut output = String::new();
        encode(s, &mut output).unwrap();
        assert_eq!(output.len(), encoded_len(s));
        output
    }

    #[test]
    fn empty() {
        assert_eq!(encoded(""), "");
    }

    #[test]
    fn no_line_ending() {
        assert_eq!(encoded("Hello"), "Hello");
    }

    #[test]
    fn crlf_is_kept() {
        assert_eq!(encoded("Hello\r\nWorld\r\n"), "Hello\r\nWorld\r\n");
        assert_eq!(encoded("\r\n\r\n"), "\r\n\r\n");
    }

    #[test]
    fn line_feed() {
        assert_eq!(encoded("Hello\nWorld\n"), "Hello\r\nWorld\r\n");
        assert_eq!(encoded("\n"), "\r\n");
        assert_eq!(encoded("\n\n\nHello"), "\r\n\r\n\r\nHello");
    }

    #[test]
    fn mixed() {
        assert_eq!(
            encoded("a\nb\r\nc\n\r\nd\r\n\ne"),
            "a\r\nb\r\nc\r\n\r\nd\r\n\r\ne"
        );
    }

    #[test]
    fn carriage_return_is_kept() {
        assert_eq!(encoded("Hello\rWorld\r"), "Hello\rWorld\r");
        assert_eq!(encoded("\r\r\n\r"), "\r\r\n\r");
    }

    #[test]
    fn not_ascii() {
        assert_eq!(encoded("Adrián\n📬\n"), "Adrián\r\n📬\r\n");
    }

    #[test]
    fn every_short_text() {
        // Every sequence of up to 6 of these
        const PARTS: [&str; 4] = ["\r", "\n", "a", "é"];

        for len in 0..=6_u32 {
            for mut n in 0..PARTS.len().pow(len) {
                let mut s = String::new();
                for _ in 0..len {
                    s.push_str(PARTS[n % PARTS.len()]);
                    n /= PARTS.len();
                }

                let output = encoded(&s);
                // No line feed is left without its carriage return, and
                // taking the ones that were added away gives `s` back
                assert!(!output.starts_with('\n') && !output.contains("a\n"));
                assert!(!output.contains("é\n") && !output.contains("\n\n"));
                let mut restored = String::new();
                let mut inputs = s.chars().peekable();
                for c in output.chars() {
                    if inputs.peek() == Some(&c) {
                        inputs.next();
                        restored.push(c);
                    } else {
                        // Only a carriage return before a line feed is added
                        assert_eq!(c, '\r', "{s:?} as {output:?}");
                        assert_eq!(inputs.peek(), Some(&'\n'), "{s:?} as {output:?}");
                    }
                }
                assert_eq!(restored, s);
            }
        }
    }
}
