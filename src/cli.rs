use clap::{Args, Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "quill",
    version,
    about = "Textile Desktop Fabric Cyber CLI - Fast Unix Socket Client",
    long_about = "Quill is the official lightweight CLI for Textile desktop capability fabric.\nCommunicates directly with the daemon over local Unix domain sockets."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Ping the Textile daemon to test connectivity
    Ping,

    /// Execute a registered strand directly
    Call {
        /// Name of the strand to execute
        strand: String,

        /// Positional arguments passed to the strand in schema order
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,

        /// Raw JSON string of arguments for complex schemas
        #[arg(short, long)]
        json: Option<String>,

        /// 6-digit 2FA TOTP code for privileged strands
        #[arg(short, long)]
        otp: Option<String>,

        /// Disable real-time lifecycle trace output
        #[arg(long)]
        no_trace: bool,
    },

    /// Inspect and discover registered strands
    Strands(StrandsArgs),

    /// Manage installed capability yarns and activation state
    Yarns(YarnsArgs),

    /// Inspect Tapestry blackboard slots, running tasks, and live telemetry
    Tapestry(TapestryArgs),

    /// 2FA TOTP security authentication and status
    Auth(AuthArgs),

    /// Manage the Textile background daemon
    Daemon(DaemonArgs),
}

#[derive(Args, Debug)]
pub struct StrandsArgs {
    #[command(subcommand)]
    pub command: Option<StrandSubcommand>,

    /// Fuzzy search strands
    #[arg(short, long)]
    pub fuzzy: bool,
}

#[derive(Subcommand, Debug)]
pub enum StrandSubcommand {
    /// List all registered strands
    List,

    /// Display schema and documentation for a strand
    Info {
        /// Strand name
        strand: String,
    },

    /// Search strands by keyword
    Find {
        /// Search query
        query: Option<String>,
    },
}

#[derive(Args, Debug)]
pub struct YarnsArgs {
    #[command(subcommand)]
    pub command: Option<YarnSubcommand>,
}

#[derive(Subcommand, Debug)]
pub enum YarnSubcommand {
    /// List all discovered and installed capability yarns
    List,

    /// Inspect detailed metadata for an installed yarn
    Info {
        /// Yarn name
        yarn: String,
    },

    /// Enable a capability yarn
    Enable {
        /// Yarn name
        yarn: String,
    },

    /// Disable a capability yarn
    Disable {
        /// Yarn name
        yarn: String,
    },

    /// Toggle activation state of a capability yarn
    Toggle {
        /// Yarn name
        yarn: String,
    },

    /// Render yarn runtime layer hierarchy tree
    Tree,

    /// Reload capability yarns from search paths
    Reload,

    /// Install a capability yarn from a Git repository
    Install {
        /// Git repository URL or local path
        url: String,

        /// Optional name override for the yarn
        #[arg(short, long)]
        name: Option<String>,

        /// Optional branch, tag, or commit reference
        #[arg(short, long = "ref")]
        ref_name: Option<String>,
    },

    /// Uninstall an installed capability yarn
    Uninstall {
        /// Yarn name to uninstall
        name: String,
    },

    /// Update one or all installed capability yarns
    Update {
        /// Optional yarn name to update (updates all if omitted)
        name: Option<String>,

        /// Optional branch, tag, or commit reference
        #[arg(short, long = "ref")]
        ref_name: Option<String>,
    },

    /// List installed git package yarns with commit and path info
    #[command(alias = "list-installed")]
    Installed,
}

#[derive(Args, Debug)]
pub struct TapestryArgs {
    #[command(subcommand)]
    pub command: Option<TapestrySubcommand>,
}

#[derive(Subcommand, Debug)]
pub enum TapestrySubcommand {
    /// Inspect blackboard sensory slots
    State,

    /// List active background tasks
    Tasks,

    /// Cancel a running task by ID
    Cancel {
        /// Task identifier
        task_id: String,
    },

    /// Stream live telemetry events from dedicated event socket
    Stream,
}

#[derive(Args, Debug)]
pub struct AuthArgs {
    #[command(subcommand)]
    pub command: Option<AuthSubcommand>,
}

#[derive(Subcommand, Debug)]
pub enum AuthSubcommand {
    /// Show current 2FA status and secret
    Show,

    /// Print current 6-digit TOTP code
    Code,

    /// Verify a 6-digit TOTP code
    Verify {
        /// 6-digit TOTP code
        code: String,
    },
}

#[derive(Args, Debug)]
pub struct DaemonArgs {
    #[command(subcommand)]
    pub command: DaemonSubcommand,
}

#[derive(Subcommand, Debug)]
pub enum DaemonSubcommand {
    /// Check daemon status and socket connectivity
    Status,

    /// Start the daemon process in foreground
    Run,

    /// Stop the running daemon process
    Stop,
}
