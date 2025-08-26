mod command;

use crate::command::{LSCommand, SetupCommand, LS_COMMAND_NAME, SETUP_COMMAND_NAME};
use anyhow::anyhow;
use clap::{crate_description, crate_name, crate_version, Command, CommandFactory, FromArgMatches};

// TODO: Run the scripts to setup the app role and its managed policies
// TODO: Run the setup command till its succesful

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli_matches = Command::new(crate_name!())
        .about(crate_description!())
        .version(crate_version!())
        .subcommand_required(true)
        .subcommands([LSCommand::command(), SetupCommand::command()])
        .get_matches();

    match cli_matches.subcommand() {
        Some((s, matches)) => {
            if s == SETUP_COMMAND_NAME {
                let client = boomtube_aws_s3::S3Client::new().await?;
                client.create_bucket().await?;
                Ok(())
            } else if s == LS_COMMAND_NAME {
                let command =
                    LSCommand::from_arg_matches(matches).expect("Failed to parse command");
                let client = boomtube_aws_s3::S3Client::new().await?;
                let res = client.list_objects(command.path).await?;
                if res.contents.is_none() {
                    println!("No objects found that match: {:#?}", res.prefix());
                } else {
                    for object in res.contents.unwrap().iter() {
                        if let Some(key) = object.key() {
                            println!("{}", key)
                        }
                    }
                }
                Ok(())
            } else {
                Err(anyhow!("Unknown subcommand"))
            }
        }
        None => Err(anyhow!("Missing required subcommand")),
    }
}
