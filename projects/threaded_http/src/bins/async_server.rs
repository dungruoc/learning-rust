use std::{path::PathBuf, sync::Arc};

use clap::Parser;
use threaded_http::http::AsyncServer;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> tokio::io::Result<()> {
    let args = Cli::parse();
    let (port, serve_dir) = (args.port, PathBuf::from(args.dir));

    // Ensure we have an absolute path for canonicalization
    let serve_dir = match serve_dir.canonicalize() {
        Ok(p) => p,
        Err(e) => {
            eprintln!(
                "Error: Cannot access directory '{}': {}",
                serve_dir.display(),
                e
            );
            std::process::exit(1);
        }
    };

    let serve_dir = Arc::new(serve_dir);
    let addr = format!("127.0.0.1:{}", port);
    println!(
        "Server starting, serving {} at http://{}",
        serve_dir.display(),
        addr
    );

    let listener = TcpListener::bind(&addr).await?;

    loop {
        match listener.accept().await {
            Ok((socket, addr)) => {
                let mut socket = socket;
                let dir = Arc::clone(&serve_dir);
                tokio::spawn(async move {
                    println!("Connection accepted from {}", addr);
                    AsyncServer::handle_connection(&mut socket, dir).await;
                });
            }
            Err(e) => {
                eprintln!("Error accepting connection: {}", e);
            }
        }
    }
}

#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    #[arg(short, long, default_value_t = 8080)]
    port: u16,
    #[arg(short, long, default_value_t = "./www".to_string())]
    dir: String,
}
