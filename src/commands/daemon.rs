use colored::Colorize;
use std::fs;
use std::process::{self, Command};

use crate::cli::DaemonSubcommand;
use crate::client::UnixSocketClient;
use crate::paths::{get_events_socket_path, get_pid_file_path, get_primary_socket_path};

pub fn handle_daemon(client: &UnixSocketClient, cmd: DaemonSubcommand) {
    match cmd {
        DaemonSubcommand::Status => handle_daemon_status(client),
        DaemonSubcommand::Run => handle_daemon_run(),
        DaemonSubcommand::Stop => handle_daemon_stop(client),
    }
}

fn handle_daemon_status(client: &UnixSocketClient) {
    let sock = get_primary_socket_path();
    let events_sock = get_events_socket_path();
    let pid_file = get_pid_file_path();

    let pid = if pid_file.exists() {
        fs::read_to_string(&pid_file)
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "unknown".to_string())
    } else {
        "none".to_string()
    };

    println!("\n  {}", "Textile Daemon Status".cyan().bold());
    println!("  Primary Socket:  {}", sock.display().to_string().white());
    println!(
        "  Events Socket:   {}",
        events_sock.display().to_string().white()
    );
    println!(
        "  PID File:        {} (PID: {})",
        pid_file.display().to_string().dimmed(),
        pid.yellow()
    );

    match client.request("daemon.status", None) {
        Ok(status) => {
            let running = status
                .get("running")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let uptime = status
                .get("uptime_seconds")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0);
            let sub_count = status
                .get("event_subscribers_count")
                .and_then(|v| v.as_i64())
                .unwrap_or(0);

            let status_badge = if running {
                "RUNNING (ONLINE)".green().bold()
            } else {
                "STOPPED".red().bold()
            };

            println!("  Daemon State:    {status_badge}");
            println!("  Uptime:          {uptime:.1}s");
            println!("  Event Listeners: {sub_count}\n");
        }
        Err(err) => {
            println!(
                "  Daemon State:    {}",
                "OFFLINE (NOT RUNNING)".red().bold()
            );
            println!("  Error:           {}\n", err.dimmed());
        }
    }
}

fn handle_daemon_run() {
    println!("{}", "Starting Textile daemon in foreground...".dimmed());

    let status = Command::new("python")
        .args(["-m", "textile.daemon.server"])
        .status();

    match status {
        Ok(exit_status) => {
            if !exit_status.success() {
                process::exit(exit_status.code().unwrap_or(1));
            }
        }
        Err(err) => {
            eprintln!(
                "{}: Failed to start Textile daemon: {err}",
                "Error".red().bold()
            );
            process::exit(1);
        }
    }
}

fn handle_daemon_stop(client: &UnixSocketClient) {
    let pid_file = get_pid_file_path();
    let pid_opt = if pid_file.exists() {
        fs::read_to_string(&pid_file)
            .ok()
            .and_then(|s| s.trim().parse::<i32>().ok())
    } else {
        None
    };

    // First attempt graceful shutdown over socket RPC
    let _ = client.request("daemon.stop", None);

    // If PID is known, ensure SIGTERM
    if let Some(pid) = pid_opt {
        unsafe {
            libc::kill(pid, libc::SIGTERM);
        }
        println!(
            "  {} Sent termination signal to Textile daemon (PID {pid}).",
            "✓".green().bold()
        );
    } else {
        println!(
            "  {} Sent shutdown request to Textile daemon.",
            "✓".green().bold()
        );
    }
}
