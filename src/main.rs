//! gray-account CLI entry point.
//!
//! `manifest`, `login`, `whoami`, `logout` and `help` run as ordinary shell
//! commands; no arguments starts the NDJSON sidecar protocol over stdio.

use std::io::IsTerminal;

use gray_account::{Reply, account, cloud, manifest, marketplace};
use serde::Deserialize;
use serde_json::{Value, json};

const USAGE: &str = "gray-account — your gray.alignment.id account

usage: gray-account <command> [args]
       (the same commands run as `gray account <command>` in the gray CLI)

commands:
  login [code]      exchange an enrollment code and store the registry token
  whoami            show the stored token's identity
  logout            revoke and forget the stored token
  cloud [connect [code]|status|logout|<message>]
                    your hosted Gray machine on gray.alignment.id
  manifest          print the plugin manifest (used by gray at install)
  version           print the version
  help              show this text

with no arguments on a pipe, gray-account runs the NDJSON sidecar protocol
on stdio (that is how gray talks to it).";

#[derive(Deserialize)]
struct Request {
    #[serde(default)]
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

#[tokio::main(flavor = "multi_thread")]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("manifest") => {
            println!("{}", serde_json::to_string(&manifest::manifest())?);
            Ok(())
        }
        Some("login") => match args.get(1).map(String::as_str) {
            Some("-h" | "--help") => {
                println!(
                    "usage: gray login <enrollment-code>\n\nget a code at https://gray.alignment.id"
                );
                Ok(())
            }
            code if account::normalize_code(code.unwrap_or_default()).is_none()
                && std::io::stdin().is_terminal()
                && std::io::stdout().is_terminal() =>
            {
                run(account::login_modal().await)
            }
            code => run(account::login(code, true).await),
        },
        Some("whoami") => run(account::whoami().await),
        Some("logout") => run(account::logout().await),
        Some("cloud") => run(cloud::run(&args[1..], std::io::stdin().is_terminal()).await),
        Some("marketplace") => {
            let args = &args[1..];
            if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
                let text = marketplace::run(args).await?;
                if !text.is_empty() {
                    println!("{text}");
                }
                Ok(())
            } else {
                run(marketplace::summary(&args.join(" ")).await)
            }
        }
        Some(verb @ ("new" | "check" | "build" | "release" | "publish" | "maker")) => {
            eprintln!("{}", moved(verb, &args[1..]));
            std::process::exit(2);
        }
        Some("-h" | "--help" | "help") => {
            println!("{USAGE}");
            Ok(())
        }
        Some("-V" | "--version" | "version") => {
            println!("gray-account {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some(other) => {
            eprintln!("unknown command '{other}'\n\n{USAGE}");
            std::process::exit(2);
        }
        // A TTY stdin can never be the host (piped stdin is the spawn
        // signal), so bare `gray account` in a terminal means "show me what
        // this is" — print help instead of waiting on sidecar frames.
        None if std::io::stdin().is_terminal() => {
            println!("{USAGE}");
            Ok(())
        }
        None => sidecar().await,
    }
}

/// Where a command for building plugins went, with the line to run instead.
fn moved(verb: &str, rest: &[String]) -> String {
    let mut command = vec!["gray plugin-dev maker".to_string()];
    if verb != "maker" {
        command.push(verb.to_string());
    }
    command.extend(rest.iter().cloned());
    format!(
        "building and publishing plugins moved to the plugin-dev plugin:\n  \
         gray plugin install plugin-dev\n  {}",
        command.join(" ")
    )
}

fn run(result: anyhow::Result<String>) -> anyhow::Result<()> {
    match result {
        Ok(text) => {
            println!("{text}");
            Ok(())
        }
        Err(e) => {
            eprintln!("error: {e:#}");
            std::process::exit(1);
        }
    }
}

/// NDJSON sidecar: one JSON request per stdin line, one reply per stdout
/// line. Requests run concurrently — the `input/submit` hook must answer
/// at once even while a slow `/cloud status` or marketplace call is in
/// flight — and every frame goes through [`gray_account::emit`] so replies
/// and `host/say` requests never interleave mid-line. Lines without a
/// `method` (gray's replies to our `host/say`) and notifications are
/// ignored, except `plugin/shutdown`, which exits.
async fn sidecar() -> anyhow::Result<()> {
    let mut lines =
        tokio::io::AsyncBufReadExt::lines(tokio::io::BufReader::new(tokio::io::stdin()));
    while let Some(line) = lines.next_line().await? {
        if line.trim().is_empty() {
            continue;
        }
        let request: Request = match serde_json::from_str(&line) {
            Ok(request) => request,
            Err(_) => continue,
        };
        let has_id = request.id.is_some();
        if !has_id && request.method != "plugin/shutdown" {
            continue;
        }
        if request.method == "plugin/shutdown" {
            if let Reply::ResultThenExit(result) =
                gray_account::handle(&request.method, &request.params, has_id).await
            {
                gray_account::emit(&json!({
                    "id": request.id.unwrap_or(Value::Null),
                    "result": result,
                }));
            }
            return Ok(());
        }
        tokio::spawn(async move {
            let id = request.id.unwrap_or(Value::Null);
            let frame = match gray_account::handle(&request.method, &request.params, true).await {
                Reply::Result(result) | Reply::ResultThenExit(result) => {
                    json!({ "id": id, "result": result })
                }
                Reply::MethodNotFound => json!({
                    "id": id,
                    "error": { "code": -32601, "message": "method not found" },
                }),
                Reply::Exit => return,
            };
            gray_account::emit(&frame);
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::moved;

    #[test]
    fn a_moved_command_names_the_line_to_run_instead() {
        let rest = ["--dir".to_string(), "/p".to_string()];
        assert!(moved("publish", &rest).ends_with("gray plugin-dev maker publish --dir /p"));
        assert!(moved("maker", &["new".to_string()]).ends_with("gray plugin-dev maker new"));
    }
}
