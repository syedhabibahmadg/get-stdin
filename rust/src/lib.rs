use std::io::{self, IsTerminal, Read};

/// Reads standard input to EOF. By default, callers can pass false to skip terminals.
pub fn get_stdin_bytes(allow_tty: bool) -> io::Result<Vec<u8>> {
    let stdin = io::stdin();
    read_bytes(stdin.lock(), stdin.is_terminal(), allow_tty)
}

/// Reads UTF-8 text, removing a leading BOM and replacing malformed UTF-8.
pub fn get_stdin(allow_tty: bool) -> io::Result<String> {
    get_stdin_bytes(allow_tty).map(|bytes| decode(&bytes))
}

pub fn read_bytes(mut input: impl Read, is_tty: bool, allow_tty: bool) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    if !is_tty || allow_tty {
        input.read_to_end(&mut bytes)?;
    }
    Ok(bytes)
}

pub fn read_text(input: impl Read, is_tty: bool, allow_tty: bool) -> io::Result<String> {
    read_bytes(input, is_tty, allow_tty).map(|bytes| decode(&bytes))
}

fn decode(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes)).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_preserve_bom_and_invalid_sequences() {
        let input = b"\xef\xbb\xbfA\xff";
        assert_eq!(read_bytes(&input[..], false, false).unwrap(), input);
        assert_eq!(read_text(&input[..], false, false).unwrap(), "A\u{fffd}");
    }

    #[test]
    fn terminal_reads_require_opt_in() {
        assert_eq!(read_text(&b"hello"[..], true, false).unwrap(), "");
        assert_eq!(read_text(&b"hello"[..], true, true).unwrap(), "hello");
    }
}
