use clap::Parser;
use std::{net::TcpListener, path::PathBuf, sync::Arc};
use threaded_http::{http::Server, tpool::ThreadPool};

fn main() {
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

    let pool = ThreadPool::new(4);

    let listener = TcpListener::bind(addr).unwrap();
    for stream in listener.incoming() {
        println!("New incoming stream");
        let mut stream = stream.unwrap();
        let dir = Arc::clone(&serve_dir);
        pool.execute(move || {
            Server::handle_connection(&mut stream, dir);
        });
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
