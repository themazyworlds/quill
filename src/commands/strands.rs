use colored::Colorize;
use comfy_table::{Table, presets::UTF8_FULL};
use serde_json::json;
use std::process;

use crate::cli::StrandSubcommand;
use crate::client::UnixSocketClient;

pub fn handle_strands(client: &UnixSocketClient, cmd: Option<StrandSubcommand>, fuzzy: bool) {
    match cmd {
        Some(StrandSubcommand::List) | None => {
            if fuzzy {
                handle_strands_find(client, None);
            } else {
                handle_strands_list(client);
            }
        }
        Some(StrandSubcommand::Info { strand }) => handle_strand_info(client, &strand),
        Some(StrandSubcommand::Find { query }) => handle_strands_find(client, query.as_deref()),
    }
}

fn format_flags(item: &serde_json::Value) -> String {
    let mut flags = Vec::new();
    if item.get("confirm").and_then(|v| v.as_bool()).unwrap_or(false) {
        flags.push("2FA");
    }
    if item.get("net").and_then(|v| v.as_bool()).unwrap_or(false) {
        flags.push("NET");
    }
    let has_write = item
        .get("write")
        .and_then(|v| v.as_array())
        .map(|a| !a.is_empty())
        .unwrap_or(false);
    if has_write {
        flags.push("RW");
    } else {
        flags.push("RO");
    }
    flags.join(" ")
}

fn handle_strands_list(client: &UnixSocketClient) {
    let strands_val = match client.request("strands.list", None) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{}: {err}", "Error".red().bold());
            process::exit(1);
        }
    };

    let strands = match strands_val.as_array() {
        Some(arr) => arr,
        None => {
            println!("No strands registered.");
            return;
        }
    };

    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(vec!["Strand", "Yarn", "Flags", "Description"]);

    for item in strands {
        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let yarn = item.get("yarn_name").and_then(|v| v.as_str()).unwrap_or("");
        let flags = format_flags(item);
        let desc = item
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .lines()
            .next()
            .unwrap_or("");

        table.add_row(vec![name, yarn, &flags, desc]);
    }

    println!("{table}");
    println!("\n  {} registered strands", strands.len());
}

fn handle_strand_info(client: &UnixSocketClient, strand_name: &str) {
    let info = match client.request("strands.get", Some(json!({"name": strand_name}))) {
        Ok(v) if !v.is_null() => v,
        _ => {
            eprintln!(
                "{}: Strand '{strand_name}' not found.",
                "Error".red().bold()
            );
            process::exit(1);
        }
    };

    let yarn = info
        .get("yarn_name")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");
    let desc = info
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let confirm = info.get("confirm").and_then(|v| v.as_bool()).unwrap_or(false);
    let net = info.get("net").and_then(|v| v.as_bool()).unwrap_or(false);
    let timeout = info.get("timeout").and_then(|v| v.as_f64()).unwrap_or(30.0);
    let cap = info.get("capability").and_then(|v| v.as_str());

    println!(
        "\n  {} {}",
        "Strand:".cyan().bold(),
        strand_name.white().bold()
    );
    println!("  {}     {}", "Yarn:".cyan().bold(), yarn.magenta());
    let mut sec_flags = Vec::new();
    if confirm {
        sec_flags.push("2FA Required".yellow().bold());
    } else {
        sec_flags.push("Auto-Approved".green().bold());
    }
    if net {
        sec_flags.push("Network Allowed".red().bold());
    }
    println!(
        "  {} {}",
        "Security:".cyan().bold(),
        sec_flags
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
            .join(" • ")
    );
    println!("  {}  {}s", "Timeout:".cyan().bold(), timeout);
    if let Some(c) = cap {
        println!("  {}     {}", "Capability:".cyan().bold(), c.blue());
    }
    if let Some(reads) = info.get("read").and_then(|v| v.as_array())
        && !reads.is_empty()
    {
        let r_str = reads
            .iter()
            .filter_map(|x| x.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        println!("  {}     {}", "Read:".cyan().bold(), r_str.dimmed());
    }
    if let Some(writes) = info.get("write").and_then(|v| v.as_array())
        && !writes.is_empty()
    {
        let w_str = writes
            .iter()
            .filter_map(|x| x.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        println!("  {}    {}", "Write:".cyan().bold(), w_str.dimmed());
    }
    println!("  {} {}", "Description:".cyan().bold(), desc.dimmed());

    if let Some(params) = info.get("parameters").and_then(|p| p.as_object())
        && !params.is_empty()
    {
        println!("\n  {}", "Parameters:".cyan().bold());
        for (p_name, p_schema) in params {
            let p_type = p_schema
                .get("type")
                .and_then(|t| t.as_str())
                .unwrap_or("any");
            let p_desc = p_schema
                .get("description")
                .and_then(|d| d.as_str())
                .unwrap_or("");
            println!(
                "    • {} ({}) - {}",
                p_name.white().bold(),
                p_type.yellow(),
                p_desc.dimmed()
            );
        }
    }
    println!();
}

fn handle_strands_find(client: &UnixSocketClient, query: Option<&str>) {
    let q = query.unwrap_or("").to_lowercase();
    let strands_val = match client.request("strands.list", None) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{}: {err}", "Error".red().bold());
            process::exit(1);
        }
    };

    let strands = match strands_val.as_array() {
        Some(arr) => arr,
        None => return,
    };

    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(vec!["Strand", "Yarn", "Flags", "Description"]);

    let mut count = 0;
    for item in strands {
        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let yarn = item.get("yarn_name").and_then(|v| v.as_str()).unwrap_or("");
        let flags = format_flags(item);
        let desc = item
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        if q.is_empty()
            || name.to_lowercase().contains(&q)
            || desc.to_lowercase().contains(&q)
            || yarn.to_lowercase().contains(&q)
        {
            table.add_row(vec![
                name,
                yarn,
                &flags,
                desc.lines().next().unwrap_or(""),
            ]);
            count += 1;
        }
    }

    println!("{table}");
    println!("\n  Found {count} matching strands");
}
