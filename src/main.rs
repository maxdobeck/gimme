use clap::{command, Arg, ArgMatches, Command};
use gimme::contacts;
use gimme::hyperlinks;
use gimme::sources;

fn cli() -> Command {
    command!()
        .version(env!("CARGO_PKG_VERSION"))
        .arg(
            Arg::new("email")
                .long("email")
                .action(clap::ArgAction::SetTrue)
                .help("Find all emails"),
        )
        .arg(
            Arg::new("phone")
                .long("phone")
                .action(clap::ArgAction::SetTrue)
                .help("Find all potential phone numbers"),
        )
        .arg(
            Arg::new("link")
                .long("link")
                .action(clap::ArgAction::SetTrue)
                .help("Find all URL hyperlinks"),
        )
        .arg(
            Arg::new("host")
                .long("host")
                .action(clap::ArgAction::SetTrue)
                .help("Find hosts and group ports (e.g. host:22,80)"),
        )
}

fn run(cmds: &ArgMatches, input: &str) {
    if cmds.get_flag("email") {
        let emails = contacts::find_emails(input);
        match emails.len() {
            0 => println!("No emails found"),
            _ => emails.iter().for_each(|e| println!("{}", e)),
        }
    };

    if cmds.get_flag("phone") {
        let phone_nums = contacts::find_phone_nums(input);
        match phone_nums.len() {
            0 => println!("No phone numbers found"),
            _ => phone_nums.iter().for_each(|p| println!("{}", p)),
        }
    };

    if cmds.get_flag("link") {
        let links = hyperlinks::find_links(input);
        match links.len() {
            0 => println!("No links found"),
            _ => links.iter().for_each(|l| println!("{}", l)),
        }
    };

    if cmds.get_flag("host") {
        let hosts = gimme::hosts::find_hosts(input);
        match hosts.len() {
            0 => println!("No hosts found"),
            _ => hosts.iter().for_each(|h| println!("{}", h)),
        }
    }
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    let cmds = cli().get_matches();
    let (input, origin) = sources::get_input_with_origin();
    log::debug!("reading {} bytes from {}", input.len(), origin);
    let start = std::time::Instant::now();
    run(&cmds, &input);
    log::debug!("scan finished in {:?}", start.elapsed());
}

#[cfg(test)]
mod tests {
    #[test]
    fn parses_extractor_flags() {
        let matches = super::cli()
            .try_get_matches_from(["gimme", "--email", "--link"])
            .unwrap();
        assert!(matches.get_flag("email"));
        assert!(!matches.get_flag("phone"));
        assert!(matches.get_flag("link"));
    }

    #[test]
    fn supports_standard_version_flag() {
        let err = super::cli()
            .try_get_matches_from(["gimme", "--version"])
            .unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::DisplayVersion);
    }
}
