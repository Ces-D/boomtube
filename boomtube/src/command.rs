use std::ffi::OsString;

use clap::{builder::OsStringValueParser, Arg, Command, CommandFactory, FromArgMatches};

// Commands
pub const LS_COMMAND_NAME: &'static str = "ls";
pub const SETUP_COMMAND_NAME: &'static str = "setup";

pub struct LSCommand {
    pub path: OsString,
}

impl CommandFactory for LSCommand {
    fn command() -> Command {
        Command::new(LS_COMMAND_NAME)
                      .about("List S3 directory contents")
                      .long_about("S3 buckets do not technically have a filesystem. For semantic understanding this is called a `path`.")
                      .arg(
                          Arg::new("path")
                              .value_parser(OsStringValueParser::new())
                              .default_value("."),
                      )
    }
    fn command_for_update() -> Command {
        Self::command()
    }
}

impl FromArgMatches for LSCommand {
    fn from_arg_matches(matches: &clap::ArgMatches) -> Result<Self, clap::Error> {
        let path = matches
            .get_one::<OsString>("path")
            .cloned()
            .unwrap_or_else(|| OsString::from("."));
        Ok(LSCommand { path })
    }
    fn update_from_arg_matches(&mut self, matches: &clap::ArgMatches) -> Result<(), clap::Error> {
        if let Some(dir) = matches.get_one::<OsString>("path") {
            self.path = dir.clone();
        }
        Ok(())
    }
}

pub struct SetupCommand {}

impl CommandFactory for SetupCommand {
    fn command() -> Command {
        Command::new(SETUP_COMMAND_NAME)
            .about("Setup the boomtube. Creates all AWS resources")
            .long_about("Creates the S3 bucket with the required security.")
    }

    fn command_for_update() -> Command {
        Self::command()
    }
}
