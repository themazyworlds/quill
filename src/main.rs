mod cli;
mod client;
mod commands;
mod paths;

use clap::Parser;
use colored::Colorize;

use cli::{Cli, Commands};
use client::UnixSocketClient;

fn main() {
    let cli = Cli::parse();
    let client = UnixSocketClient::new();

    match cli.command {
        Commands::Ping => match client.request("ping", None) {
            Ok(val) => {
                let msg = val.as_str().unwrap_or("pong");
                println!("{msg}");
            }
            Err(err) => {
                eprintln!("{}: {err}", "Error".red().bold());
                std::process::exit(1);
            }
        },
        Commands::Call {
            strand,
            args,
            json,
            otp,
            no_trace,
        } => {
            commands::call::execute_call(
                &client,
                &strand,
                &args,
                json.as_deref(),
                otp.as_deref(),
                no_trace,
            );
        }
        Commands::Strands(args) => {
            commands::strands::handle_strands(&client, args.command, args.fuzzy);
        }
        Commands::Yarns(args) => {
            commands::yarns::handle_yarns(&client, args.command);
        }
        Commands::Tapestry(args) => {
            commands::tapestry::handle_tapestry(&client, args.command);
        }
        Commands::Auth(args) => {
            commands::auth::handle_auth(&client, args.command);
        }
        Commands::Daemon(args) => {
            commands::daemon::handle_daemon(&client, args.command);
        }
    }
}
