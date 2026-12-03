use clap::Parser;
use digest::clap::{Commands, MyArgs};
use digest::hasher;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = MyArgs::parse();

    let hash = match args.command {
        Commands::File { path } => match hasher::digest_file(&path, args.algo) {
            Ok(hash) => hash,
            Err(e) => {
                eprintln!("Unable to open or read file: \"{}\", due to: {}", path, e);
                return ExitCode::FAILURE;
            }
        },
        Commands::Text { text } => hasher::digest_text(&text, args.algo),
    };

    println!("{hash}");
    ExitCode::SUCCESS
}
