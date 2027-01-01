//! The plugin manifest gray reads at install and sidecar startup.

/// Declares the account commands: slash commands in the chat, argv subcommands
/// under `gray account …` in a shell.
pub fn manifest() -> serde_json::Value {
    serde_json::json!({
        "name": "account",
        "version": env!("CARGO_PKG_VERSION"),
        "protocol": "1.1",
        "tools": [],
        // `/cloud` mode: the hook claims submitted messages while it's on
        // (a no-op `{}` otherwise); replies print via `host/say`.
        "hooks": ["input/submit"],
        "capabilities": ["host.say"],
        "commands": ["/login", "/whoami", "/logout", "/cloud", "/marketplace", "/feedback"],
        "completion": [
            "login", "whoami", "logout", "cloud", "marketplace",
        ],
    })
}
