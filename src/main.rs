use clap::{Parser, Subcommand};
use std::{collections::HashMap, fs, io::{self, Write}};
use commit_reveal::Commitment;
use uuid::Uuid;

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

    // Check if the commitments.json exists
    if !std::path::Path::new("commitments.json").exists() {
        fs::write("commitments.json", "{}").unwrap();
    }

    // upload all commitments from the json file
    let data = fs::read_to_string("commitments.json").unwrap();
    
    // Initialization the HashMap
    let mut commitments: HashMap<String, String> = serde_json::from_str(&data).unwrap_or_default();

    match cli.command {
        Commands::Commit => commit(&mut commitments),
        Commands::Reveal => reveal(&mut commitments),
    }

}

fn commit(commitments: &mut HashMap<String, String>)  {
    print!("Enter your secret: ");
    io::stdout().flush().unwrap();

    let mut secret = String::new();
    io::stdin().read_line(&mut secret).unwrap();
    let secret = secret.trim();

    // Create the commit
    let commit = Commitment::new(secret);

    // Generating a unique id
    let id = Uuid::new_v4();
    let id_str = id.to_string();

    println!("Your Salt (save this!): {}", commit.get_salt_hex());
    println!("Your Unique ID (save this!): {}", id_str);
    println!("Commitment hash {}", commit.get_hash_hex());

    commitments.insert(id_str, commit.get_hash_hex());

    let updated_json = serde_json::to_string_pretty(&commitments).unwrap();

    fs::write("commitments.json", updated_json).unwrap();
}

fn reveal(commitments: &mut HashMap<String, String>) {
    println!("Reveal your secret: ");
    io::stdout().flush().unwrap();

    let mut secret = String::new();
    io::stdin().read_line(&mut secret).unwrap();
    let secret_bytes = secret.trim().as_bytes();

    println!("Reveal your salt (hex): ");
    io::stdout().flush().unwrap();

    let mut salt_hex = String::new();
    io::stdin().read_line(&mut salt_hex).unwrap();
    let salt_bytes = hex::decode(salt_hex.trim()).expect("Invalid hex");

    println!("Enter the commitment ID: ");
    let mut user_id = String::new(); // store user input
    io::stdin().read_line(&mut user_id).expect("Failed to read line");

    let user_id = user_id.trim();

    // single lookup + extract hash
    match commitments.get(user_id) {
        Some(stored_hash) => {
            println!("Great, ID exists in the system");

            if Commitment::verify(stored_hash, secret_bytes, &salt_bytes) {
                println!("Correct secret and salt");
            } else {
                println!("Incorrect secret or salt");
            }
        }
        None => {
            println!("ID does not exist in the system");
        }
    }

}