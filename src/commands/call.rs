use colored::Colorize;
use serde_json::{Map, Value, json};
use std::process;

use crate::client::UnixSocketClient;

pub fn execute_call(
    client: &UnixSocketClient,
    strand_name: &str,
    raw_args: &[String],
    json_arg: Option<&str>,
    otp_arg: Option<&str>,
    no_trace: bool,
) {
    let mut parsed_kwargs: Map<String, Value> = Map::new();
    let mut positional: Vec<String> = Vec::new();

    if let Some(json_str) = json_arg {
        match serde_json::from_str::<Value>(json_str) {
            Ok(Value::Object(map)) => parsed_kwargs = map,
            Ok(_) => {
                eprintln!(
                    "{}: JSON arguments must be a JSON object",
                    "Error".red().bold()
                );
                process::exit(1);
            }
            Err(err) => {
                eprintln!(
                    "{}: Failed to parse JSON arguments: {err}",
                    "Error".red().bold()
                );
                process::exit(1);
            }
        }
    } else if !raw_args.is_empty() {
        for arg in raw_args {
            if let Some((k, v)) = arg.split_once('=') {
                parsed_kwargs.insert(k.trim().to_string(), Value::String(v.trim().to_string()));
            } else {
                positional.push(arg.clone());
            }
        }
    }

    let mut effective_otp = otp_arg.map(|s| s.to_string());
    if effective_otp.is_none()
        && let Some(Value::String(o)) = parsed_kwargs.get("otp")
    {
        effective_otp = Some(o.clone());
    }

    let payload = json!({
        "strand": strand_name,
        "args": Value::Object(parsed_kwargs),
        "positional_args": positional,
        "otp": effective_otp,
        "caller": "quill",
        "enable_trace": !no_trace,
    });

    let res = match client.request("strands.call", Some(payload)) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("\n{}: {err}", "Error".red().bold());
            process::exit(1);
        }
    };

    let success = res
        .get("success")
        .and_then(|s| s.as_bool())
        .unwrap_or(false);
    let output = res.get("output");

    if let Some(out) = output {
        if let Some(s) = out.as_str() {
            println!("\n{s}");
        } else {
            println!("\n{out}");
        }
    }

    if !success {
        process::exit(1);
    }

    // Print banner directly from response
    let yarn_name = res
        .get("yarn_name")
        .and_then(|y| y.as_str())
        .unwrap_or("unknown");

    if yarn_name != "unknown" {
        println!(
            "\n{} {} {} {}",
            "sewn by".dimmed(),
            yarn_name.cyan().bold(),
            ">".dimmed(),
            strand_name.white().bold()
        );
    }
}
