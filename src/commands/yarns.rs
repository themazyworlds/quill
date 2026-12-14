use colored::Colorize;
use comfy_table::{Table, presets::UTF8_FULL};
use serde_json::json;
use std::process;

use crate::cli::YarnSubcommand;
use crate::client::UnixSocketClient;

pub fn handle_yarns(client: &UnixSocketClient, cmd: Option<YarnSubcommand>) {
    match cmd {
        Some(YarnSubcommand::List) | None => handle_yarns_list(client),
        Some(YarnSubcommand::Info { yarn }) => handle_yarn_info(client, &yarn),
        Some(YarnSubcommand::Enable { yarn }) => handle_yarn_enable(client, &yarn),
        Some(YarnSubcommand::Disable { yarn }) => handle_yarn_disable(client, &yarn),
        Some(YarnSubcommand::Toggle { yarn }) => handle_yarn_toggle(client, &yarn),
        Some(YarnSubcommand::Tree) => handle_yarns_tree(client),
        Some(YarnSubcommand::Reload) => handle_yarns_reload(client),
        Some(YarnSubcommand::Install { url, name, ref_name }) => {
            handle_yarn_install(client, &url, name.as_deref(), ref_name.as_deref())
        }
        Some(YarnSubcommand::Uninstall { name }) => handle_yarn_uninstall(client, &name),
        Some(YarnSubcommand::Update { name, ref_name }) => {
            handle_yarn_update(client, name.as_deref(), ref_name.as_deref())
        }
        Some(YarnSubcommand::Installed) => handle_yarns_installed(client),
    }
}

fn handle_yarns_list(client: &UnixSocketClient) {
    let yarns_val = match client.request("yarns.list", None) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{}: {err}", "Error".red().bold());
            process::exit(1);
        }
    };

    let yarns = match yarns_val.as_array() {
        Some(arr) => arr,
        None => {
            println!("No yarns registered.");
            return;
        }
    };

    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(vec![
        "Yarn",
        "Layer",
        "Status",
        "Tailor",
        "Version",
        "Strands",
        "Description",
    ]);

    for item in yarns {
        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let layer = item
            .get("layer")
            .and_then(|v| v.as_i64())
            .map(|l| l.to_string())
            .unwrap_or_default();
        let enabled = item
            .get("enabled")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let status = if enabled {
            "ACTIVE".green().to_string()
        } else {
            "DISABLED".red().to_string()
        };
        let tailor = item.get("tailor").and_then(|v| v.as_str()).unwrap_or("");
        let version = item.get("version").and_then(|v| v.as_str()).unwrap_or("");
        let strands_count = item
            .get("strands_count")
            .and_then(|v| v.as_i64())
            .or_else(|| {
                item.get("strands")
                    .and_then(|v| v.as_array())
                    .map(|a| a.len() as i64)
            })
            .unwrap_or(0)
            .to_string();
        let desc = item
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .lines()
            .next()
            .unwrap_or("");

        table.add_row(vec![
            name,
            &layer,
            &status,
            tailor,
            version,
            &strands_count,
            desc,
        ]);
    }

    println!("{table}");
    println!("\n  {} registered capability yarns", yarns.len());
}

fn handle_yarn_info(client: &UnixSocketClient, yarn_name: &str) {
    let info = match client.request("yarns.get", Some(json!({"name": yarn_name}))) {
        Ok(v) if !v.is_null() => v,
        _ => {
            eprintln!(
                "{}: Yarn '{yarn_name}' is not installed.",
                "Error".red().bold()
            );
            process::exit(1);
        }
    };

    let layer = info.get("layer").and_then(|v| v.as_i64()).unwrap_or(0);
    let enabled = info
        .get("enabled")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let status_str = if enabled {
        "ACTIVE".green().bold()
    } else {
        "DISABLED".red().bold()
    };
    let tailor = info
        .get("tailor")
        .and_then(|v| v.as_str())
        .unwrap_or("textile");
    let version = info
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("0.1.0");
    let source = info
        .get("source_file")
        .and_then(|v| v.as_str())
        .unwrap_or("built-in / dynamic");
    let desc = info
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let deps = info
        .get("dependencies")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_else(|| "none".to_string());

    println!(
        "\n  {} {}",
        "Yarn Info:".cyan().bold(),
        yarn_name.white().bold()
    );
    println!("  {}        {}", "Status:".cyan().bold(), status_str);
    println!("  {}         {}", "Layer:".cyan().bold(), layer);
    println!("  {}       {}", "Version:".cyan().bold(), version.green());
    println!("  {}        {}", "Tailor:".cyan().bold(), tailor);
    println!("  {}        {}", "Source:".cyan().bold(), source.dimmed());
    println!("  {}  {}", "Dependencies:".cyan().bold(), deps);
    println!("  {}   {}", "Description:".cyan().bold(), desc.dimmed());

    if let Some(strands) = info.get("strands").and_then(|v| v.as_array())
        && !strands.is_empty()
    {
        println!("\n  {}", "Strands:".cyan().bold());
        for s in strands {
            if let Some(s_name) = s.as_str() {
                println!("    • {}", s_name.white().bold());
            }
        }
    }
    println!();
}

fn handle_yarn_enable(client: &UnixSocketClient, yarn_name: &str) {
    match client.request("yarns.enable", Some(json!({"name": yarn_name}))) {
        Ok(_) => println!(
            "  {} Enabled yarn {}.",
            "✓".green().bold(),
            yarn_name.white().bold()
        ),
        Err(err) => {
            eprintln!(
                "{}: Failed to enable yarn '{yarn_name}': {err}",
                "Error".red().bold()
            );
            process::exit(1);
        }
    }
}

fn handle_yarn_disable(client: &UnixSocketClient, yarn_name: &str) {
    match client.request("yarns.disable", Some(json!({"name": yarn_name}))) {
        Ok(_) => println!(
            "  {} Disabled yarn {}.",
            "✓".yellow().bold(),
            yarn_name.white().bold()
        ),
        Err(err) => {
            eprintln!(
                "{}: Failed to disable yarn '{yarn_name}': {err}",
                "Error".red().bold()
            );
            process::exit(1);
        }
    }
}

fn handle_yarn_toggle(client: &UnixSocketClient, yarn_name: &str) {
    match client.request("yarns.toggle", Some(json!({"name": yarn_name}))) {
        Ok(v) => {
            let active = v.as_bool().unwrap_or(false);
            let state_str = if active {
                "enabled".green().bold()
            } else {
                "disabled".yellow().bold()
            };
            println!(
                "  {} Toggled yarn {} to {state_str}.",
                "✓".white().bold(),
                yarn_name.white().bold()
            );
        }
        Err(err) => {
            eprintln!(
                "{}: Failed to toggle yarn '{yarn_name}': {err}",
                "Error".red().bold()
            );
            process::exit(1);
        }
    }
}

fn handle_yarns_tree(client: &UnixSocketClient) {
    let tree_val = match client.request("yarns.tree", None) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{}: {err}", "Error".red().bold());
            process::exit(1);
        }
    };

    println!("\n{}", "Yarn Runtime Hierarchy".cyan().bold());
    if let Some(obj) = tree_val.as_object() {
        let mut layers: Vec<i64> = obj.keys().filter_map(|k| k.parse::<i64>().ok()).collect();
        layers.sort_by(|a, b| b.cmp(a)); // Descending layer order

        for layer in layers {
            println!("└── Layer {layer}");
            if let Some(yarns) = obj.get(&layer.to_string()).and_then(|v| v.as_array()) {
                for y in yarns {
                    let name = y.get("name").and_then(|v| v.as_str()).unwrap_or("");
                    let enabled = y.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
                    let count = y.get("strands_count").and_then(|v| v.as_i64()).unwrap_or(0);
                    let status = if enabled {
                        "ACTIVE".green()
                    } else {
                        "DISABLED".red()
                    };
                    println!("    ├── {name} [{status}] ({count} strands)");
                }
            }
        }
    }
    println!();
}

fn handle_yarns_reload(client: &UnixSocketClient) {
    match client.request("yarns.reload", None) {
        Ok(v) => {
            let count = v
                .get("reloaded_count")
                .and_then(|c| c.as_i64())
                .unwrap_or(0);
            println!(
                "  {} Reloaded {count} capability yarns from disk.",
                "✓".green().bold()
            );
        }
        Err(err) => {
            eprintln!("{}: Failed to reload yarns: {err}", "Error".red().bold());
            process::exit(1);
        }
    }
}

fn handle_yarn_install(
    client: &UnixSocketClient,
    url: &str,
    name: Option<&str>,
    ref_name: Option<&str>,
) {
    let mut params = serde_json::Map::new();
    params.insert("repo_url".to_string(), json!(url));
    if let Some(n) = name {
        params.insert("name".to_string(), json!(n));
    }
    if let Some(r) = ref_name {
        params.insert("ref".to_string(), json!(r));
    }

    println!("Installing yarn from {}...", url.cyan());
    let res = match client.request("yarns.install", Some(serde_json::Value::Object(params))) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{}: {err}", "Error".red().bold());
            process::exit(1);
        }
    };

    let success = res.get("success").and_then(|v| v.as_bool()).unwrap_or(false);
    if !success {
        let err = res
            .get("error")
            .and_then(|v| v.as_str())
            .unwrap_or("Installation failed");
        eprintln!("{}: Failed to install yarn: {err}", "Error".red().bold());
        process::exit(1);
    }

    let yarn_name = res.get("yarn_name").and_then(|v| v.as_str()).unwrap_or("<unknown>");
    let path = res.get("install_path").and_then(|v| v.as_str()).unwrap_or("<unknown>");
    let commit = res.get("commit_sha").and_then(|v| v.as_str()).unwrap_or("");
    let short_commit = if commit.len() > 7 { &commit[..7] } else { commit };

    println!("\n  {} Installed yarn {}", "Success:".green().bold(), yarn_name.white().bold());
    println!("  {}     {}", "Location:".cyan().bold(), path.dimmed());
    if !short_commit.is_empty() {
        println!("  {}       {}", "Commit:".cyan().bold(), short_commit.yellow());
    }
    if let Some(strands) = res.get("strands").and_then(|v| v.as_array())
        && !strands.is_empty()
    {
        println!("  {}      {} discovered", "Strands:".cyan().bold(), strands.len());
        for s in strands {
            if let Some(s_name) = s.as_str() {
                println!("    - {}", s_name.white());
            }
        }
    }
    println!();
}

fn handle_yarn_uninstall(client: &UnixSocketClient, name: &str) {
    let params = json!({"name": name});
    let res = match client.request("yarns.uninstall", Some(params)) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{}: {err}", "Error".red().bold());
            process::exit(1);
        }
    };

    let success = res.get("success").and_then(|v| v.as_bool()).unwrap_or(false);
    if !success {
        let err = res
            .get("error")
            .and_then(|v| v.as_str())
            .unwrap_or("Uninstall failed");
        eprintln!("{}: Failed to uninstall yarn '{name}': {err}", "Error".red().bold());
        process::exit(1);
    }

    println!("  {} Uninstalled yarn {}.", "Success:".green().bold(), name.white().bold());
}

fn handle_yarn_update(
    client: &UnixSocketClient,
    name: Option<&str>,
    ref_name: Option<&str>,
) {
    let mut params = serde_json::Map::new();
    if let Some(n) = name {
        params.insert("name".to_string(), json!(n));
    }
    if let Some(r) = ref_name {
        params.insert("ref".to_string(), json!(r));
    }

    let target_label = name.unwrap_or("all installed yarns");
    println!("Updating {}...", target_label.cyan());

    let res = match client.request("yarns.update", Some(serde_json::Value::Object(params))) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{}: {err}", "Error".red().bold());
            process::exit(1);
        }
    };

    let results = match res.get("results").and_then(|v| v.as_array()) {
        Some(arr) if !arr.is_empty() => arr,
        _ => {
            println!("No yarns eligible for update.");
            return;
        }
    };

    for r in results {
        let yarn_name = r.get("yarn_name").and_then(|v| v.as_str()).unwrap_or("<unknown>");
        let success = r.get("success").and_then(|v| v.as_bool()).unwrap_or(false);
        if !success {
            let err = r.get("error").and_then(|v| v.as_str()).unwrap_or("Update failed");
            eprintln!("  {} {}: {err}", "Failed:".red().bold(), yarn_name.white().bold());
            continue;
        }

        let updated = r.get("updated").and_then(|v| v.as_bool()).unwrap_or(false);
        let prev_commit = r.get("previous_commit").and_then(|v| v.as_str()).unwrap_or("");
        let new_commit = r.get("new_commit").and_then(|v| v.as_str()).unwrap_or("");
        let short_prev = if prev_commit.len() > 7 { &prev_commit[..7] } else { prev_commit };
        let short_new = if new_commit.len() > 7 { &new_commit[..7] } else { new_commit };

        if updated {
            println!(
                "  {} {} ({} -> {})",
                "Updated:".green().bold(),
                yarn_name.white().bold(),
                short_prev.dimmed(),
                short_new.yellow()
            );
        } else {
            println!(
                "  {} {} is already up to date ({})",
                "Unchanged:".dimmed(),
                yarn_name.white(),
                short_new.yellow()
            );
        }
    }
}

fn handle_yarns_installed(client: &UnixSocketClient) {
    let list_val = match client.request("yarns.list_installed", None) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{}: {err}", "Error".red().bold());
            process::exit(1);
        }
    };

    let packages = match list_val.as_array() {
        Some(arr) if !arr.is_empty() => arr,
        _ => {
            println!("No git-managed yarn packages installed.");
            return;
        }
    };

    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(vec![
        "Yarn",
        "Status",
        "Branch",
        "Commit",
        "Strands",
        "Path",
    ]);

    for pkg in packages {
        let name = pkg.get("yarn_name").and_then(|v| v.as_str()).unwrap_or("");
        let enabled = pkg.get("is_enabled").and_then(|v| v.as_bool()).unwrap_or(false);
        let status = if enabled {
            "ACTIVE".green().to_string()
        } else {
            "DISABLED".red().to_string()
        };
        let branch = pkg.get("branch").and_then(|v| v.as_str()).unwrap_or("-");
        let commit = pkg.get("commit_sha").and_then(|v| v.as_str()).unwrap_or("");
        let short_commit = if commit.len() > 7 { &commit[..7] } else { commit };
        let strands_count = pkg
            .get("strands")
            .and_then(|v| v.as_array())
            .map(|a| a.len().to_string())
            .unwrap_or_else(|| "0".to_string());
        let path = pkg.get("path").and_then(|v| v.as_str()).unwrap_or("");

        table.add_row(vec![
            name,
            &status,
            branch,
            short_commit,
            &strands_count,
            path,
        ]);
    }

    println!("{table}");
    println!("\n  {} installed git package yarns", packages.len());
}
