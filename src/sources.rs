use arboard::Clipboard;
use std::io::{self, IsTerminal, Read};

/// Get the contents of the clipboard.
pub fn get_clipboard() -> String {
    let mut board = Clipboard::new().unwrap();
    board.get_text().unwrap_or_else(|e| panic!("{}", e))
}

/// Read data passed in on STDIN (until EOF).
pub fn get_stdin() -> String {
    read_stdin(io::stdin())
}

fn read_stdin(mut reader: impl Read) -> String {
    let mut contents = String::new();
    if let Err(e) = reader.read_to_string(&mut contents) {
        panic!("{}", e);
    }
    contents
}

/// Read from the clipboard in an interactive terminal, or from STDIN when
/// piped/redirected (e.g. `cat notes.txt | gimme --email`).
pub fn get_input() -> String {
    select_input(io::stdin().is_terminal(), get_stdin, get_clipboard)
}

fn select_input(
    stdin_is_terminal: bool,
    stdin_fn: impl FnOnce() -> String,
    clipboard_fn: impl FnOnce() -> String,
) -> String {
    if stdin_is_terminal {
        clipboard_fn()
    } else {
        stdin_fn()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_stdin_until_eof() {
        let data = "alice@example.com\nhttps://example.com\n";
        assert_eq!(super::read_stdin(data.as_bytes()), data);
    }

    #[test]
    fn handles_empty_stdin() {
        assert_eq!(super::read_stdin("".as_bytes()), "");
    }

    #[test]
    fn uses_clipboard_when_stdin_is_a_terminal() {
        let got = super::select_input(true, || "stdin".to_string(), || "clipboard".to_string());
        assert_eq!(got, "clipboard");
    }

    #[test]
    fn uses_stdin_when_piped_or_redirected() {
        let got = super::select_input(false, || "stdin".to_string(), || "clipboard".to_string());
        assert_eq!(got, "stdin");
    }
}
