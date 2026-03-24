# Commit-Reveal CLI Tool

A simple Rust command-line tool implementing the commit-reveal scheme, useful for understanding the foundations of zero-knowledge proofs. Users can commit to a secret and later reveal it to verify the commitment without exposing the secret prematurely.


## Table of Contents
   1. [Overview](#1-Overview)
   2. [Features](#2-Features)
   3. [Installation](#3-Installation)
   4. [Usage](#4-Usage)
   5. [Code Structure](#5-Code-Structure)
   6. [Design Decisions](#6-Design-Decisions)
   7. [Future Improvements](#6-Future-Improvements)

## 1. Overview

The tool allows users to:

1. Commit to a secret string using a random salt and SHA256 hashing.
2. Reveal the secret and salt later to verify the commitment.

This pattern is widely used in cryptography and is the base concept behind zero-knowledge proofs.

## 2. Features

1. Simple CLI interface with commit and reveal commands using clap.
2. Generates random salt for each commitment to prevent predictability.
3. Uses SHA256 hashing for commitments.
4. Verifies the secret against the original commitment.

## 3. Installation

Clone the repository:
```bash
git clone <repo-url>
cd commit_reveal
```

Add dependencies in Cargo.toml:

```rust
[dependencies]
clap = { version = "4.3", features = ["derive"] }
sha2 = "0.10"
rand = "0.8"
hex = "0.4"
```

Build the project:
```bash
cargo build --release
```
Run the CLI tool:
```bash
cargo run -- <command>
```

## 4. Usage

The CLI has two main commands:

### 1. Commit
```bash
cargo run -- commit
```
1. Prompts the user to enter a secret.
2. Generates a random salt and computes a SHA256 hash of (secret + salt).
3. Outputs:
    - Salt (hex format) – save this!
    - Commitment hash (hex format) – save this!

### 2. Reveal
```bash
cargo run -- reveal
```

1. Prompts the user to enter the secret and salt used during commitment.
2. Asks for the original commitment hash.
3. Verifies whether the combination of secret + salt matches the original commitment.
4. Output:
    - ✅ Correct secret and salt
    - ❌ Incorrect secret or salt

## 5. Code Structure

### 1. CLI (main.rs)

Uses `clap` for command parsing:

```rust
Commands::Commit => commit(),
Commands::Reveal => reveal(),
```
Functions `commit()` and `reveal()` handle user input and call `Commitment` methods.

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
verify(secret_bytes: &[u8], salt_bytes: &[u8], revealed_hash: &str) -> bool
```
Checks if the revealed secret + salt matches the commitment hash.

## 6. Design Decisions

### 1. Using SHA256 for Hashing
- Reason: SHA256 is a widely used cryptographic hash function that is secure, deterministic, and fast.
- Benefit: Ensures the commitment hash is unpredictable without the secret and salt, forming the core of the commit-reveal scheme.

### 2. Random Salt Generation
- Reason: A random salt prevents attackers from guessing or precomputing commitment hashes.
- Implementation: 16-byte salt generated via `rand::thread_rng()`.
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
    - Salts are generated as raw byte arrays (`[0u8; 16]`) and also stored in hex for display.
    - During verification, user-provided hex strings (for salt and commitment hash) are decoded back into bytes before recomputing the hash.
- Benefit:
    - This approach ensures consistency between commit and reveal, keeps the CLI interface user-friendly, and maintains cryptographic correctness.
### 4. Hexadecimal Encoding
- Both salt and hash are displayed in hex format.
- Reasoning:
    - Human-readable and easy to store/transfer.
    - Simplifies input during the reveal phase.
    - Compatible with external systems that expect hex strings.
### 5. User-Managed Storage of Commitments
- Reason: For simplicity, the program does not store commitments internally.
- Benefit: Reduces complexity while keeping the tool stateless; users retain control of their own commitment and salt.
### 6. Command-Line Interface (CLI) Using Clap
- Reason: `clap` provides a clean, maintainable way to define multiple commands (`commit` and `reveal`).
- Benefit: Improves usability and makes it easy to extend with additional commands in the future.

### 7. Verification Logic
- Reason: Instead of storing the commitment internally, the program recomputes the hash from the provided secret and salt and compares it with the user-provided hash.
- Benefit: Maintains stateless design, keeps verification secure, and demonstrates the fundamental concept of commit-reveal clearly.

## 7. Future Improvements

1. Allow multiple commitments stored in memory (`HashMap`).
2. Improve salt generation for stronger randomness (e.g., `32 bytes`).
3. Extend to Merkle tree commitments for multiple secret verification.
4. Introduce finite fields and elliptic curve operations.
5. Add polynomial commitments to commit multiple secrets as coefficients.
6. Integrate a smart contract to store and verify commitments on-chain.
7. Explore threshold cryptography / multi-party computation (MPC) for joint commitments or proofs in collaborative scenarios.
