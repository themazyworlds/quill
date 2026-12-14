use std::env;
use std::path::PathBuf;

/// Resolve runtime directory for Textile Unix domain sockets.
pub fn get_runtime_dir() -> PathBuf {
    let base = env::var("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let uid = unsafe { libc::getuid() };
            PathBuf::from(format!("/run/user/{uid}"))
        });
    base.join("textile")
}

/// Return path to the primary RPC Unix domain socket (textile.sock).
pub fn get_primary_socket_path() -> PathBuf {
    get_runtime_dir().join("textile.sock")
}

/// Return path to the dedicated event stream Unix domain socket (textile-events.sock).
pub fn get_events_socket_path() -> PathBuf {
    get_runtime_dir().join("textile-events.sock")
}

/// Return path to daemon PID file (textile.pid).
pub fn get_pid_file_path() -> PathBuf {
    get_runtime_dir().join("textile.pid")
}
