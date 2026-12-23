use std::env;
use std::process;

use blood_lsp::{BloodLanguageServer, ServerConfig};
use tower_lsp::{LspService, Server};
use tracing_subscriber::EnvFilter;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_help() {
    eprintln!(
        "blood-lsp {VERSION} — Hybrid Language Server for Blood\n\
         \n\
         USAGE:\n\
             blood-lsp [OPTIONS]\n\
         \n\
         OPTIONS:\n\
             --blood-bin <PATH>   Path to the `blood` compiler binary (default: `blood` on PATH)\n\
             --no-upstream        Disable delegating to `blood lsp` and run standalone analysis only\n\
             --log-level <LEVEL>  Log verbosity: error, warn, info, debug, trace (default: warn)\n\
             -V, --version        Print version information\n\
             -h, --help           Print this help message"
    );
}

fn parse_args() -> ServerConfig {
    let mut config = ServerConfig::default();
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                process::exit(0);
            }
            "-V" | "--version" => {
                println!("blood-lsp {VERSION}");
                process::exit(0);
            }
            "--blood-bin" => {
                if let Some(bin) = args.next() {
                    config.blood_bin = bin;
                } else {
                    eprintln!("error: --blood-bin requires a path argument");
                    process::exit(2);
                }
            }
            "--no-upstream" => {
                config.enable_upstream = false;
            }
            "--log-level" => {
                if let Some(level) = args.next() {
                    config.log_level = level;
                } else {
                    eprintln!("error: --log-level requires a level argument");
                    process::exit(2);
                }
            }
            other => {
                if let Some(bin) = other.strip_prefix("--blood-bin=") {
                    config.blood_bin = bin.to_string();
                } else if let Some(level) = other.strip_prefix("--log-level=") {
                    config.log_level = level.to_string();
                } else {
                    eprintln!("error: unknown argument `{other}`\n");
                    print_help();
                    process::exit(2);
                }
            }
        }
    }

    if let Ok(env_bin) = env::var("BLOOD_BIN") {
        if !env_bin.trim().is_empty() && config.blood_bin == "blood" {
            config.blood_bin = env_bin;
        }
    }

    config
}

#[tokio::main]
async fn main() {
    let config = parse_args();

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(format!("blood_lsp={}", config.log_level)));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let (service, socket) =
        LspService::new(|client| BloodLanguageServer::new(client, config.clone()));
    Server::new(stdin, stdout, socket).serve(service).await;
}
