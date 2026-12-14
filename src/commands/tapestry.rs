use colored::Colorize;
use comfy_table::{Table, presets::UTF8_FULL};
use serde_json::{Value, json};
use std::process;

use crate::cli::TapestrySubcommand;
use crate::client::UnixSocketClient;

pub fn handle_tapestry(client: &UnixSocketClient, cmd: Option<TapestrySubcommand>) {
    match cmd {
        Some(TapestrySubcommand::State) | None => handle_tapestry_state(client),
        Some(TapestrySubcommand::Tasks) => handle_tapestry_tasks(client),
        Some(TapestrySubcommand::Cancel { task_id }) => handle_tapestry_cancel(client, &task_id),
        Some(TapestrySubcommand::Stream) => handle_tapestry_stream(client),
    }
}

fn handle_tapestry_state(client: &UnixSocketClient) {
    let slots_val = match client.request("tapestry.slots", None) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{}: {err}", "Error".red().bold());
            process::exit(1);
        }
    };

    let slots = match slots_val.as_object() {
        Some(map) if !map.is_empty() => map,
        _ => {
            println!("Tapestry blackboard is empty (no active slots).");
            return;
        }
    };

    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(vec!["Slot Key", "Value"]);

    for (k, v) in slots {
        let val_str = if let Some(s) = v.as_str() {
            s.to_string()
        } else {
            v.to_string()
        };
        table.add_row(vec![k, &val_str]);
    }

    println!("{table}");
    println!("\n  {} blackboard slots tracked", slots.len());
}

fn handle_tapestry_tasks(client: &UnixSocketClient) {
    let tasks_val = match client.request("tapestry.tasks.active", None) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{}: {err}", "Error".red().bold());
            process::exit(1);
        }
    };

    let tasks = match tasks_val.as_array() {
        Some(arr) if !arr.is_empty() => arr,
        _ => {
            println!("No active background tasks running in Tapestry.");
            return;
        }
    };

    let mut table = Table::new();
    table.load_style(UTF8_FULL);
    table.set_header(vec!["Task ID", "Strand", "Tier", "Start Time", "Status"]);

    for t in tasks {
        let task_id = t.get("task_id").and_then(|v| v.as_str()).unwrap_or("");
        let strand = t.get("strand_name").and_then(|v| v.as_str()).unwrap_or("");
        let tier = t.get("tier").and_then(|v| v.as_str()).unwrap_or("unknown");
        let start = t.get("start_time").and_then(|v| v.as_str()).unwrap_or("");
        let status = t
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or("running");

        table.add_row(vec![task_id, strand, tier, start, status]);
    }

    println!("{table}");
    println!("\n  {} active tasks running", tasks.len());
}

fn handle_tapestry_cancel(client: &UnixSocketClient, task_id: &str) {
    match client.request("tapestry.tasks.cancel", Some(json!({"task_id": task_id}))) {
        Ok(v) => {
            let cancelled = v
                .get("cancelled")
                .and_then(|c| c.as_bool())
                .unwrap_or(false);
            if cancelled {
                println!(
                    "  {} Cancelled task {}.",
                    "✓".green().bold(),
                    task_id.white().bold()
                );
            } else {
                println!(
                    "  Task {} was not found or already finished.",
                    task_id.yellow()
                );
            }
        }
        Err(err) => {
            eprintln!(
                "{}: Failed to cancel task '{task_id}': {err}",
                "Error".red().bold()
            );
            process::exit(1);
        }
    }
}

fn handle_tapestry_stream(client: &UnixSocketClient) {
    println!(
        "{}",
        "Streaming real-time Textile telemetry events... Press Ctrl+C to terminate.".dimmed()
    );
    let res = client.stream_events(|event: Value| {
        let topic = event
            .get("topic")
            .and_then(|t| t.as_str())
            .unwrap_or("unknown");
        let urgency = event
            .get("urgency")
            .and_then(|u| u.as_str())
            .unwrap_or("notice");
        let summary = event.get("summary").and_then(|s| s.as_str()).unwrap_or("");

        let urg_badge = match urgency.to_lowercase().as_str() {
            "flash" | "critical" | "alert" => urgency.red().bold(),
            "notice" => urgency.yellow().bold(),
            _ => urgency.dimmed(),
        };

        println!(
            "[{}] [{}] {}",
            topic.cyan().bold(),
            urg_badge,
            summary.white()
        );
    });

    if let Err(err) = res {
        eprintln!("{}: {err}", "Stream error".red().bold());
        process::exit(1);
    }
}
