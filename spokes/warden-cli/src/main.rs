//! Minimal operator CLI parser.
//!
//! Daemon RPCs are not implemented; recognized commands return explicit
//! unavailable errors instead of panicking.

use warden_core::{Error, Result, SessionId};

const USAGE: &str = "\
wardenctl commands:
  doctor
  session list
  session attach <session-id>
  policy show
  policy test <action-json>
  spoke list";

#[derive(Debug, PartialEq, Eq)]
enum Cmd {
    Help,
    Session(SessionVerb),
    Policy(PolicyVerb),
    Spoke(SpokeVerb),
    Doctor,
}

#[derive(Debug, PartialEq, Eq)]
enum SessionVerb {
    List,
    Attach(SessionId),
}

#[derive(Debug, PartialEq, Eq)]
enum PolicyVerb {
    Show,
    Test(String),
}

#[derive(Debug, PartialEq, Eq)]
enum SpokeVerb {
    List,
}

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match parse(&argv).and_then(dispatch) {
        Ok(()) => {}
        Err(error) => {
            eprintln!("wardenctl: {error}");
            std::process::exit(1);
        }
    }
}

fn parse(argv: &[String]) -> Result<Cmd> {
    let parts: Vec<_> = argv.iter().map(String::as_str).collect();
    match parts.as_slice() {
        [] | ["help"] | ["--help"] | ["-h"] => Ok(Cmd::Help),
        ["doctor"] => Ok(Cmd::Doctor),
        ["session", "list"] => Ok(Cmd::Session(SessionVerb::List)),
        ["session", "attach", session] if !session.trim().is_empty() => Ok(Cmd::Session(
            SessionVerb::Attach(SessionId((*session).to_owned())),
        )),
        ["policy", "show"] => Ok(Cmd::Policy(PolicyVerb::Show)),
        ["policy", "test", action] if !action.trim().is_empty() => {
            Ok(Cmd::Policy(PolicyVerb::Test((*action).to_owned())))
        }
        ["spoke", "list"] => Ok(Cmd::Spoke(SpokeVerb::List)),
        _ => Err(Error::InvalidInput(format!(
            "unrecognized command\n\n{USAGE}"
        ))),
    }
}

fn dispatch(command: Cmd) -> Result<()> {
    match command {
        Cmd::Help => {
            println!("{USAGE}");
            Ok(())
        }
        Cmd::Session(SessionVerb::List) => Err(Error::NotImplemented("daemon session-list RPC")),
        Cmd::Session(SessionVerb::Attach(_)) => {
            Err(Error::NotImplemented("daemon session-attach RPC"))
        }
        Cmd::Policy(PolicyVerb::Show) => Err(Error::NotImplemented("daemon policy-show RPC")),
        Cmd::Policy(PolicyVerb::Test(_)) => Err(Error::NotImplemented("daemon policy-test RPC")),
        Cmd::Spoke(SpokeVerb::List) => Err(Error::NotImplemented("daemon spoke-list RPC")),
        Cmd::Doctor => Err(Error::NotImplemented("daemon readiness RPC")),
    }
}

#[cfg(test)]
mod tests {
    use super::{parse, Cmd, PolicyVerb, SessionVerb, SpokeVerb};
    use warden_core::SessionId;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn empty_arguments_show_help() {
        assert_eq!(parse(&[]).expect("empty command is help"), Cmd::Help);
    }

    #[test]
    fn supported_commands_parse_without_panicking() {
        assert_eq!(
            parse(&args(&["session", "list"])).expect("session list"),
            Cmd::Session(SessionVerb::List)
        );
        assert_eq!(
            parse(&args(&["session", "attach", "s-1"])).expect("session attach"),
            Cmd::Session(SessionVerb::Attach(SessionId("s-1".to_owned())))
        );
        assert_eq!(
            parse(&args(&["policy", "show"])).expect("policy show"),
            Cmd::Policy(PolicyVerb::Show)
        );
        assert_eq!(
            parse(&args(&["policy", "test", "{}"])).expect("policy test"),
            Cmd::Policy(PolicyVerb::Test("{}".to_owned()))
        );
        assert_eq!(
            parse(&args(&["spoke", "list"])).expect("spoke list"),
            Cmd::Spoke(SpokeVerb::List)
        );
    }

    #[test]
    fn malformed_commands_return_an_error() {
        assert!(parse(&args(&["session", "attach"])).is_err());
        assert!(parse(&args(&["unknown"])).is_err());
    }
}
