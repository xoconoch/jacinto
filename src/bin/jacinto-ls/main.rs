use std::io::Write;

use config::Config;
use rpc::Transport;

mod backend;
mod config;
mod diagnostics;
mod document_state;
mod ignored_lints_io;
mod io_utils;
mod lsp;
mod pos_conv;
mod rpc;

use backend::Backend;

static DEFAULT_ADDRESS: &str = "127.0.0.1:4000";

fn parse_args() -> bool {
    let mut stdio = false;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--stdio" | "-s" => stdio = true,
            "--help" | "-h" => {
                println!(
                    "Start a language server to provide grammar checking inside of developer environments."
                );
                println!();
                println!("Usage: jacinto-ls [OPTIONS]");
                println!();
                println!("Options:");
                println!("  -s, --stdio  Set to listen on standard input / output rather than TCP");
                println!("  -h, --help   Print help");
                println!("  -V, --version  Print version");
                std::process::exit(0);
            }
            "--version" | "-V" => {
                println!("jacinto-ls {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            _ => {}
        }
    }
    stdio
}

fn run(mut transport: Transport) -> anyhow::Result<()> {
    let mut backend = Backend::new(Config::default());
    while let Some(message) = transport.read_message()? {
        if backend.handle_message(&mut transport, message)? {
            break;
        }
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let stdio = parse_args();

    if stdio {
        run(Transport::stdio())
    } else {
        let listener = std::net::TcpListener::bind(DEFAULT_ADDRESS)?;
        println!("Listening on {DEFAULT_ADDRESS}");
        std::io::stdout().flush()?;
        let (stream, _) = listener.accept()?;
        run(Transport::tcp(stream)?)
    }
}
