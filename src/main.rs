use clap::{Parser, Subcommand};
use std::io::{self, Write};
use commit_reveal::Commitment;

#[derive(Parser)]
#[command(name = "commit_reveal")]
#[command(about = "Commit-reveal CLI tool")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Commit,
    Reveal,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Commit => commit(),
        Commands::Reveal => reveal(),
    }
}

fn commit() {
    print!("Enter your secret: ");
    io::stdout().flush().unwrap();

    let mut secret = String::new();
    io::stdin().read_line(&mut secret).unwrap();
    let secret = secret.trim();

    let commit = Commitment::new(secret);
    println!("Your Salt (save this!): {}", commit.get_salt_hex());
    println!("Commitment hash (save this!): {}", commit.get_hash_hex());
}

fn reveal() {
    print!("Reveal your secret: ");
    io::stdout().flush().unwrap();

    let mut secret = String::new();
    io::stdin().read_line(&mut secret).unwrap();
    let secret_bytes = secret.trim().as_bytes();

    print!("Reveal your salt (hex): ");
    io::stdout().flush().unwrap();

    let mut salt_hex = String::new();
    io::stdin().read_line(&mut salt_hex).unwrap();
    let salt_bytes = hex::decode(salt_hex.trim()).expect("Invalid hex");

    print!("Enter the commitment hash: ");
    io::stdout().flush().unwrap();

    let mut revealed_hash = String::new();
    io::stdin().read_line(&mut revealed_hash).unwrap();

    if Commitment::verify(secret_bytes, &salt_bytes, revealed_hash.trim()) {
        println!("Correct secret and salt");
    } else {
        println!("Incorrect secret or salt");
    }
}