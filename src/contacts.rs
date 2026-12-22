extern crate regex;

use regex::Regex;

/// Extend std::String/std::&str to easily call an <Option> is_email or is_phone_number check
pub trait StringExt {
    /// Checks if the string is an email.
    /// Returns None or the String
    fn is_email(&self) -> Option<String>;
    /// Checks if the string is a phone number.
    /// Returns None or the String
    fn is_phone(&self) -> Option<String>;
}

/// Extend std::String/std::&str to easily call an <Option> is_email or is_phone_number check
impl StringExt for &str {
    fn is_email(&self) -> Option<String> {
        if strict_email(self) {
            return Some(self.to_string());
        }
        None
    }

    fn is_phone(&self) -> Option<String> {
        if valid_phone(self) {
            return Some(self.to_string());
        }
        None
    }
}

/// find_emails accepts some source &str and returns a vector of all
/// potential emails, as std::Strings.
pub fn find_emails(source: &str) -> Vec<String> {
    lazy_static! {
        static ref CANDIDATE_RE: Regex = Regex::new(
            r#"(?x)
            (?:
                "(?:\\.|[^"\\])*"(?:\.(?:"(?:\\.|[^"\\])*"|[^\s@<>(),;:"\\\[=\]]+))*
                |
                [^\s@<>(),;:"\\\[=\]]+
            )
            @
            (?: \[[^\]\s]+\] | [A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?(?:\.[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?)* )
            "#
        )
        .unwrap();
    }

    // Note: `=` is legal RFC atext so `strict_email` accepts it, but in free text
    // we exclude `=` from the local-part pattern so log labels like `email=foo@bar.com`
    // don't swallow the `email=` prefix.
    let mut emails: Vec<String> = CANDIDATE_RE
        .find_iter(source)
        .filter(|m| has_clean_boundaries(source, m.start(), m.end()))
        .map(|m| m.as_str())
        .filter(|candidate| strict_email(candidate))
        .map(|s| s.to_string())
        .collect();
    emails.sort();
    for email in &mut emails {
        *email = email.to_lowercase();
    }
    emails.dedup();
    emails
}

fn has_clean_boundaries(source: &str, start: usize, end: usize) -> bool {
    let before = &source[..start];
    let prev_ok = match before.chars().next_back() {
        None => true,
        Some(c)
            if c.is_whitespace()
                || matches!(c, '(' | '<' | '[' | '{' | '\'' | ',' | ';' | ':' | '=') =>
        {
            true
        }
        Some('"') => {
            // Opening quote around an address (e.g. JSON `"key": "a@b.com"`) is allowed;
            // a closing quote mid-token (`just"not"right@...`) is rejected.
            match before[..before.len() - 1].chars().next_back() {
                None => true,
                Some(ch) => {
                    ch.is_whitespace()
                        || matches!(ch, '(' | '<' | '[' | '{' | ',' | ';' | ':' | '=')
                }
            }
        }
        _ => false,
    };

    if !prev_ok {
        return false;
    }

    let rest = &source[end..];
    if rest.starts_with('@') || rest.starts_with("..") {
        return false;
    }
    match rest.chars().next() {
        None => true,
        Some(c)
            if c.is_whitespace() || matches!(c, ')' | '>' | ']' | '}' | ',' | ';' | '"' | '\'') =>
        {
            true
        }
        Some('.') => {
            // Allow a single sentence-ending period like "alice@example.com."
            let after_dot = &rest[1..];
            !after_dot.starts_with('.')
                && !after_dot
                    .chars()
                    .next()
                    .map(|ch| ch.is_ascii_alphanumeric())
                    .unwrap_or(false)
        }
        _ => false,
    }
}

/// find_phone_nums goes through every str in the argument and performs
/// simple regex to evalute if they are potentially a phone number
/// returns Vec<String> of results
pub fn find_phone_nums(source: &str) -> Vec<String> {
    let mut phone_nums: Vec<String> = source
        .split_whitespace()
        .filter_map(|word| word.is_phone())
        .collect();
    phone_nums.sort();
    phone_nums.dedup();
    phone_nums
}

/// Is it an email?
fn strict_email(text: &str) -> bool {
    let Some(at_idx) = find_unquoted_at(text) else {
        return false;
    };
    let local = &text[..at_idx];
    let domain = &text[at_idx + 1..];
    valid_local_part(local) && valid_domain_part(domain)
}

/// Find the single unquoted `@` separator; returns None for missing/multiple
/// separators or unbalanced quotes/escapes.
fn find_unquoted_at(text: &str) -> Option<usize> {
    let mut in_quotes = false;
    let mut escaped = false;
    let mut at_pos = None;

    for (idx, ch) in text.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_quotes && ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '"' {
            in_quotes = !in_quotes;
        } else if !in_quotes && ch == '@' {
            if at_pos.is_some() {
                return None;
            }
            at_pos = Some(idx);
        }
    }

    if in_quotes || escaped {
        None
    } else {
        at_pos
    }
}

fn valid_local_part(local: &str) -> bool {
    if local.is_empty() || local.chars().count() > 64 {
        return false;
    }

    // Split on dots outside quoted strings (quoted segments may contain dots).
    let mut segments = Vec::new();
    let mut start = 0;
    let mut in_quotes = false;
    let mut escaped = false;
    for (idx, ch) in local.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_quotes && ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '"' {
            in_quotes = !in_quotes;
        } else if !in_quotes && ch == '.' {
            segments.push(&local[start..idx]);
            start = idx + 1;
        }
    }
    segments.push(&local[start..]);

    segments.into_iter().all(valid_local_segment)
}

fn valid_local_segment(segment: &str) -> bool {
    if segment.is_empty() {
        return false;
    }
    if segment.starts_with('"') {
        if !segment.ends_with('"') || segment.len() < 2 {
            return false;
        }
        let inner = &segment[1..segment.len() - 1];
        let mut escaped = false;
        for ch in inner.chars() {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                return false;
            }
        }
        return !escaped;
    }

    segment.chars().all(|ch| {
        ch.is_ascii_alphanumeric()
            || matches!(
                ch,
                '!' | '#'
                    | '$'
                    | '%'
                    | '&'
                    | '\''
                    | '*'
                    | '+'
                    | '-'
                    | '/'
                    | '='
                    | '?'
                    | '^'
                    | '_'
                    | '`'
                    | '{'
                    | '|'
                    | '}'
                    | '~'
            )
            || (!ch.is_ascii() && !ch.is_whitespace() && !ch.is_control())
    })
}

fn valid_domain_part(domain: &str) -> bool {
    if domain.starts_with('[') && domain.ends_with(']') && domain.len() > 2 {
        let inner = &domain[1..domain.len() - 1];
        if let Some(v6) = inner.strip_prefix("IPv6:") {
            return v6.parse::<std::net::Ipv6Addr>().is_ok();
        }
        return inner.parse::<std::net::Ipv4Addr>().is_ok();
    }

    !domain.is_empty()
        && domain.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label.chars().next().unwrap().is_ascii_alphanumeric()
                && label.chars().last().unwrap().is_ascii_alphanumeric()
                && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
}

/// Simple regex check for phone numbers
fn valid_phone(text: &str) -> bool {
    lazy_static! {
        static ref RE: Regex = Regex::new(
            r"(?x)
            (?:\+?1)?                       # Country Code Optional
            [\s\.]?
            (([2-9]\d{2})|\(([2-9]\d{2})\)) # Area Code
            [\s\.\-]?
            ([2-9]\d{2})                    # Exchange Code
            [\s\.\-]?
            (\d{4})                         # Subscriber Number"
        )
        .unwrap();
    }
    RE.is_match(text)
}
// TODO move these out into a separate test file
#[cfg(test)]
mod tests {
    use super::StringExt;

    // email tests
    #[test]
    fn should_not_be_email() {
        assert_eq!("hello".is_email(), None);
        assert_eq!("hello again".is_email(), None)
    }

    #[test]
    fn should_be_email() {
        // use https://en.wikipedia.org/wiki/Email_address for valid/invalid email examples
        assert!(super::strict_email("my_email@example.com"));
        assert!(!super::strict_email("my_emaildomain.com"));
        assert!(!super::strict_email("my_email@domain..com"));
        assert!(!super::strict_email("my_emaildomaincom"));
        assert!(super::strict_email("my.email+1@example.com"));
        assert!(super::strict_email("fname1202@domain.com"));
        assert!(super::strict_email("user%example.com@example.org"));
        assert!(!super::strict_email("@example.com"));
        assert!(!super::strict_email("wrong@email@example.com"));
    }

    #[test]
    fn no_email_duplicates() {
        let sample = "hello my email is frank.roosevelt@whitehouse.gov, one more time that is frank.roosevelt@whitehouse.gov.  Just to be sure... frank.roosevelt@whitehouse.gov";
        let emails = super::find_emails(sample);
        assert_eq!(emails.len(), 1);

        let case_sensitive =
            "my tall email is EXAMPLE@EXAMPLE.COM. My short email is example@example.com.";
        let case_emails = super::find_emails(case_sensitive);
        assert_eq!(case_emails.len(), 1);
    }

    // Wikipedia "Email address" lists, fetched from https://en.wikipedia.org/wiki/Email_address
    const WIKIPEDIA_VALID_EMAILS: &[&str] = &[
        "simple@example.com",
        "very.common@example.com",
        "FirstName.LastName@EasierReading.org",
        "x@example.com",
        "long.email-address-with-hyphens@and.subdomains.example.com",
        "user.name+tag+sorting@example.com",
        "name/surname@example.com",
        "admin@example",
        "example@s.example",
        "\" \"@example.org",
        "\"jane..doe\"@example.org",
        "mailhost!username@example.org",
        "\"very.(),:;<>[]\\\".VERY.\\\"very@\\\\ \\\"very\\\".unusual\"@strange.example.com",
        "user%example.com@example.org",
        "user-@example.org",
        "postmaster@[123.123.123.123]",
        "postmaster@[IPv6:2001:0db8:85a3:0000:0000:8a2e:0370:7334]",
        "_test@[IPv6:2001:0db8:85a3:0000:0000:8a2e:0370:7334]",
        "I❤️CHOCOLATE@example.com",
    ];

    const WIKIPEDIA_INVALID_EMAILS: &[&str] = &[
        "abc.example.com",
        "a@b@c@example.com",
        "a\"b(c)d,e:f;g<h>i[j\\k]l@example.com",
        "just\"not\"right@example.com",
        "this is\"not\\allowed@example.com",
        "this\\ still\\\"not\\\\allowed@example.com",
        "1234567890123456789012345678901234567890123456789012345678901234+x@example.com",
        "i.like.underscores@but_they_are_not_allowed_in_this_part",
    ];

    #[test]
    fn wikipedia_valid_emails_pass_strict_email() {
        for email in WIKIPEDIA_VALID_EMAILS {
            assert!(super::strict_email(email), "expected valid: {:?}", email);
        }
    }

    #[test]
    fn wikipedia_invalid_emails_fail_strict_email() {
        for email in WIKIPEDIA_INVALID_EMAILS {
            assert!(!super::strict_email(email), "expected invalid: {:?}", email);
        }
    }

    #[test]
    fn wikipedia_valid_emails_extracted_from_text() {
        let document = format!("Raw dump:\n\n{}\n", WIKIPEDIA_VALID_EMAILS.join("  \n  "));
        let found = super::find_emails(&document);
        for email in WIKIPEDIA_VALID_EMAILS {
            assert!(
                found.contains(&email.to_lowercase()),
                "missing {:?} in {:?}",
                email,
                found
            );
        }
    }

    #[test]
    fn quoted_emails_with_spaces_extracted_from_prose() {
        let found = super::find_emails(
            r#"Reach "much.more than"@example.org, or simple@example.com. Done."#,
        );
        assert!(found.contains(&"\"much.more than\"@example.org".to_string()));
        assert!(found.contains(&"simple@example.com".to_string()));
    }

    #[test]
    fn key_value_log_prefixes_not_swallowed() {
        assert_eq!(
            super::find_emails("email=alice@example.com"),
            vec!["alice@example.com"]
        );
        assert_eq!(
            super::find_emails("2026-12-22 INFO email=bob.smith@example.org, status=ok"),
            vec!["bob.smith@example.org"]
        );
        assert_eq!(
            super::find_emails(r#"<a href="mailto:carol@example.com">mail</a>"#),
            vec!["carol@example.com"]
        );
    }

    #[test]
    fn equals_sign_valid_in_local_part_for_strict_email() {
        assert!(super::strict_email("alice=smith@example.com"));
        assert!(super::strict_email("email=alice@example.com"));
    }

    #[test]
    fn invalid_strings_do_not_leak_partial_email_substrings() {
        assert_eq!(
            super::find_emails(r#"just"not"right@example.com"#),
            Vec::<String>::new()
        );
        assert_eq!(
            super::find_emails(&format!("{}@example.com", "a".repeat(65))),
            Vec::<String>::new()
        );
        assert_eq!(
            super::find_emails("my_email@domain..com"),
            Vec::<String>::new()
        );
        assert_eq!(super::find_emails("foo@bar@baz.com"), Vec::<String>::new());
        assert_eq!(
            super::find_emails("not-an-email and 12345"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn json_and_html_quoted_addresses_extract_cleanly() {
        assert_eq!(
            super::find_emails(r#"{"contact": "Json@Example.com"}"#),
            vec!["json@example.com"]
        );
        assert_eq!(
            super::find_emails(r#"<a href="mailto:html@example.org">link</a>"#),
            vec!["html@example.org"]
        );
    }

    #[test]
    fn sentence_punctuation_around_valid_emails_still_extracts() {
        assert_eq!(
            super::find_emails("Send to Alice@Example.com. Or (bob@example.org), please."),
            vec!["alice@example.com", "bob@example.org"]
        );
    }

    // phone number tests
    #[test]
    fn valid_phone_number() {
        [
            "18005551234",
            "5553920011",
            "1 (800) 233-2010",
            "+1 916 222-4444",
            "+86 800 555 1234",
        ]
        .iter()
        .for_each(|n| assert!(super::valid_phone(n)));
    }

    #[test]
    fn invalid_phone_number() {
        ["123", "1", "(800)", "+1"]
            .iter()
            .for_each(|n| assert!(!super::valid_phone(n)));
    }
}
