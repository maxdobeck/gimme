# Gimme
https://crates.io/crates/gimme

Tired of sifting through webpages or long emails for someone's contact info? Pull emails and phone numbers out of your clipboard, or pipe text straight into `gimme`.

1. CTRL + A some large document or web page
1. Run `gimme --email` (or `gimme --phone`) to parse your clipboard for any phone numbers or emails.
1. `gimme` spits out anything it finds in the terminal. When STDIN is piped or redirected (not a terminal), `gimme` reads STDIN instead of the clipboard.

### Usage
Use `cargo install gimme` or build from source with `cargo build`.

`gimme --help`

Print help message.

`gimme --version`

Print the current version.

`gimme --email`

Find all emails (from STDIN if piped/redirected, otherwise from the clipboard).

`gimme --phone`

Find all potential phone numbers (from STDIN if piped/redirected, otherwise from the clipboard).

`gimme --link`

Find all URL hyperlinks (from STDIN if piped/redirected, otherwise from the clipboard).

`gimme --host`

Find hosts (URLs, domains, IPs, or `host:port` tokens) and group ports as `host:22,80` (sorted and deduplicated).

Examples:

```sh
cat server.log | gimme --email --phone
gimme --link < bookmarks.html
gimme --host < scan.log
```

## Development
Build and test with Cargo:

```sh
cargo test
cargo build
```
