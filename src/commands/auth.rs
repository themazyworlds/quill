use colored::Colorize;
use serde_json::json;
use std::process;

use crate::cli::AuthSubcommand;
use crate::client::UnixSocketClient;

pub fn handle_auth(client: &UnixSocketClient, cmd: Option<AuthSubcommand>) {
    match cmd {
        Some(AuthSubcommand::Code) | None => handle_auth_code(client),
        Some(AuthSubcommand::Show) => handle_auth_show(client),
        Some(AuthSubcommand::Verify { code }) => handle_auth_verify(client, &code),
    }
}

fn handle_auth_code(client: &UnixSocketClient) {
    let code_val = match client.request("security.totp_code", None) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{}: {err}", "Error".red().bold());
            process::exit(1);
        }
    };

    let code = code_val
        .get("code")
        .and_then(|v| v.as_str())
        .or_else(|| code_val.as_str())
        .unwrap_or("");

    if code.len() == 6 {
        println!("{} {}", &code[..3], &code[3..]);
    } else {
        println!("{code}");
    }
}

fn handle_auth_show(client: &UnixSocketClient) {
    let secret_val = match client.request("security.totp_secret", None) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{}: {err}", "Error".red().bold());
            process::exit(1);
        }
    };

    let secret = secret_val
        .get("secret")
        .and_then(|v| v.as_str())
        .or_else(|| secret_val.as_str())
        .unwrap_or("")
        .to_string();

    let uri_val = match client.request("security.totp_uri", None) {
        Ok(v) => v,
        Err(_) => serde_json::Value::Null,
    };

    let uri = uri_val
        .get("uri")
        .and_then(|v| v.as_str())
        .or_else(|| uri_val.as_str())
        .unwrap_or("")
        .to_string();

    println!("\n  {}", "Textile 2FA Security Authenticator".cyan().bold());
    println!("  Secret: {}", secret.yellow().bold());
    if !uri.is_empty() {
        println!("  URI:    {}", uri.dimmed());
    }
    println!("\n  Add this secret to your Authenticator app (Aegis, Google Authenticator, etc.)\n");
}

fn handle_auth_verify(client: &UnixSocketClient, code: &str) {
    let res = match client.request("security.verify_totp", Some(json!({"code": code}))) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{}: {err}", "Error".red().bold());
            process::exit(1);
        }
    };

    let valid = res.get("valid").and_then(|v| v.as_bool()).unwrap_or(false);
    if valid {
        println!("  {} TOTP code valid.", "✓".green().bold());
    } else {
        let err_msg = res
            .get("error")
            .and_then(|e| e.as_str())
            .unwrap_or("Invalid TOTP code");
        eprintln!("  {} {err_msg}", "✗".red().bold());
        process::exit(1);
    }
}
