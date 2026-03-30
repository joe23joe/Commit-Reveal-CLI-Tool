# Commit-Reveal CLI Tool

A simple Rust command-line tool implementing the commit-reveal scheme, useful for understanding the foundations of zero-knowledge proofs. Users can commit multiple secrets, each with a unique ID, and later reveal them to verify the commitments without exposing the secrets.

## Table of Contents
   1. [Overview](#1-Overview)
   2. [Features](#2-Features)
   3. [Installation](#3-Installation)
   4. [Usage](#4-Usage)
   5. [Code Structure](#5-Code-Structure)
   6. [Design Decisions](#6-Design-Decisions)
   7. [Future Improvements](#7-Future-Improvements)

## 1. Overview

The tool allows users to:

1. Commit multiple secret strings, each generating a unique ID, random salt, and SHA256 hash.
2. Store commitments persistently in a JSON file.
3. Reveal secret and salt using its ID and verify against the stored commitment.

This pattern is widely used in cryptography and is the base concept behind zero-knowledge proofs.

## 2. Features

1. Simple CLI interface with commit and reveal commands using clap.
2. Generates random salt for each commitment to prevent predictability.
3. Uses SHA256 hashing for commitments.
4. Stores multiple commitments in a JSON file with unique UUIDs.
5. Verifies the secret against the original commitment using the stored ID.

## 3. Installation

Clone the repository:
```bash
git clone https://github.com/joe23joe/Commit-Reveal-CLI-Tool
cd Commit-Reveal-CLI-Tool
```

Build the project:
```bash
cargo build --release
```


## 4. Usage

The CLI has two main commands:

### 1. Commit
```bash
cargo run -- commit
```
1. Prompts the user to enter a secret.
2. Generates a random salt and computes a SHA256 hash of (secret + salt).
3. Assigns a unique UUID to the commitment.
4. Stores the commitment hash in `commitments.json`.
5. Outputs:
    - Salt (hex format) – save this!
    - Unique ID (UUID) – save this!
    - Commitment hash (hex format) – for reference!

### 2. Reveal
```bash
cargo run -- reveal
```

1. Prompts the user to enter the secret and salt used during commitment.
2. Asks for the unique ID of the commitment.
3. Retrieves the stored hash from `commitments.json`.
4. Verifies whether the combination of secret + salt matches the stored commitment.
5. Output:
    - ✅ Correct secret and salt
    - ❌ Incorrect secret or salt
    - If ID not found: ID does not exist in the system

## 5. Code Structure

### 1. CLI (main.rs)

Uses `clap` for command parsing:

```rust
Commands::Commit => commit(&mut commitments),
Commands::Reveal => reveal(&mut commitments),
```
Loads and saves commitments from/to `commitments.json` using `serde_json`.
Functions `commit()` and `reveal()` handle user input, generate UUIDs, and call `Commitment` methods.

### 2. Commitment Struct (lib.rs)

#### Methods:
```rust
new(secret: &str) -> Self
```
Generates a random salt and computes SHA256 hash of (secret + salt).
```rust
generate_hash(secret_bytes: &[u8], salt_bytes: &[u8]) -> Vec<u8>
```
Core hash function combining secret and salt.
```rust
get_salt_hex() -> String
```
Returns salt as a hex string.
```rust
get_hash_hex() -> String
```
Returns commitment hash as a hex string.
```rust
verify(stored_hash: &String, secret_bytes: &[u8], salt_bytes: &[u8]) -> bool
```
Checks if the revealed secret + salt matches the stored hash.

## 6. Design Decisions

### 1. Using SHA256 for Hashing
- Reason: SHA256 is a widely used cryptographic hash function that is secure, deterministic, and fast.
- Benefit: Ensures the commitment hash is unpredictable without the secret and salt, forming the core of the commit-reveal scheme.

### 2. Random Salt Generation
- Reason: A random salt prevents attackers from guessing or precomputing commitment hashes.
- Implementation: 32-byte salt generated via `rand::thread_rng()`.
- Benefit: Strengthens security by ensuring each commitment is unique, even for identical secrets.

### 3. Bytes and Hex Conversions
- Why bytes:
    - Cryptographic hash functions like SHA256 operate on raw bytes, not strings.
    - Converting secrets and salts to bytes ensures that the hashing process is deterministic and accurate, avoiding issues with string encodings.
- Why hex encoding:
    - Raw bytes from SHA256 are not human-readable.
    - Hexadecimal encoding (`hex::encode`) converts the byte arrays into a readable, portable string format that users can save and input later during the reveal phase.
- Implementation Details:
    - Secrets are converted to bytes using `.as_bytes()`.
    - Salts are generated as raw byte arrays (`[0u8; 32]`) and also stored in hex for display.
    - During verification, user-provided hex strings (for salt) are decoded back into bytes before recomputing the hash.
- Benefit:
    - This approach ensures consistency between commit and reveal, keeps the CLI interface user-friendly, and maintains cryptographic correctness.

### 4. Hexadecimal Encoding
- Both salt and hash are displayed in hex format.
- Reasoning:
    - Human-readable and easy to store/transfer.
    - Simplifies input during the reveal phase.
    - Compatible with external systems that expect hex strings.

### 5. Persistent Storage with JSON and UUIDs
- Reason: To support multiple commitments, uses a JSON file (`commitments.json`) to store hashes keyed by UUIDs.
- Implementation: Uses `serde_json` for serialization and `uuid` for unique IDs.
- Benefit: Allows stateless operation across sessions while keeping the tool simple; users manage their IDs and salts externally.

### 6. Command-Line Interface (CLI) Using Clap
- Reason: `clap` provides a clean, maintainable way to define multiple commands (`commit` and `reveal`).
- Benefit: Improves usability and makes it easy to extend with additional commands in the future.

### 7. Verification Logic
- Reason: Retrieves the stored hash by ID and recomputes the hash from provided secret and salt for comparison.
- Benefit: Maintains stateless design, keeps verification secure, and demonstrates the fundamental concept of commit-reveal clearly.

## 7. Future Improvements
1. Allow multiple simultaneous commitments to be tracked in a `HashMap` (Done✅)
2. Improve salt generation for stronger randomness (e.g., 32 bytes) (Done✅)
3. Extend to Merkle tree commitments for multiple secret verification.
4. Introduce finite fields and elliptic curve operations.
5. Add polynomial commitments to commit multiple secrets as coefficients.
6. Integrate a smart contract to store and verify commitments on-chain.
7. Explore threshold cryptography / multi-party computation (MPC) for joint commitments or proofs in collaborative scenarios.
