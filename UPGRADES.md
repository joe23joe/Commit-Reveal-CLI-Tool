# Upgrades and Changes

This document outlines the upgrades and changes made to the Commit-Reveal CLI Tool, focusing on the implementation of multiple commitments storage using HashMap and persistent JSON storage.

## Version 0.1.1 - Multiple Commitments Support

### Overview
The tool has been upgraded to support storing multiple commitments persistently across sessions. Each commitment now has a unique UUID identifier, and all commitments are stored in a JSON file (`commitments.json`).

### Key Changes

#### 1. New Dependencies Added
- **serde**: For serialization and deserialization of data structures.
- **serde_json**: For handling JSON file operations.
- **uuid**: For generating unique identifiers for each commitment.

Updated `Cargo.toml`:
```rust
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
uuid = { version = "1.22.0", features = ["v4"] }
```

#### 2. Code Structure Updates

##### main.rs Changes
- **HashMap Integration**: Introduced `HashMap<String, String>` to store commitment IDs mapped to their hashes.
- **File Persistence**: 
  - Checks for and creates `commitments.json` if it doesn't exist.
  - Loads existing commitments from JSON on startup.
  - Saves updated commitments to JSON after each commit operation.
- **UUID Generation**: Each new commitment gets a unique UUID using `Uuid::new_v4()`.
- **Updated Function Signatures**: `commit()` and `reveal()` now take `&mut HashMap<String, String>` as a parameter.

##### lib.rs Changes
- **Updated verify() Method**: Changed signature from `verify(secret_bytes: &[u8], salt_bytes: &[u8], revealed_hash: &str)` to `verify(stored_hash: &String, secret_bytes: &[u8], salt_bytes: &[u8])` to work with stored hashes.

#### 3. User Interface Changes

##### Commit Command
- Now generates and displays a unique ID alongside salt and hash.
- Automatically stores the commitment in `commitments.json`.
- Output includes:
  - Salt (hex) - still needs to be saved by user
  - Unique ID (UUID) - must be saved by user for reveal
  - Commitment hash - displayed for reference

##### Reveal Command
- Now prompts for the unique ID instead of the commitment hash.
- Looks up the stored hash using the provided ID.
- Provides feedback if the ID doesn't exist in the system.
- Verification logic remains the same but uses stored hash.

#### 4. Design Implications

##### Benefits
- **Persistence**: Commitments survive across tool restarts.
- **Multiple Secrets**: Users can manage multiple commitments simultaneously.
- **Unique Identification**: UUIDs prevent ID collisions and provide clear identification.
- **Stateless Operation**: Tool remains stateless but with persistent storage.

##### Considerations
- **File Management**: Users need to be aware of the `commitments.json` file.
- **ID Management**: Users must save UUIDs securely, similar to salts.
- **Backward Compatibility**: Old single-commitment workflows are no longer supported; users must migrate to using IDs.

#### 5. Migration Notes
- Previous versions stored commitments in memory only. With this upgrade, commitments are now persisted.
- If upgrading from a previous version, any in-memory commitments will be lost. Users should commit again to store in JSON.
- The verification process now requires the ID instead of the hash directly.

#### 6. Future Considerations
This upgrade implements the first future improvement from the original README ("Allows multiple simultaneous commitments to be tracked in a `HashMap`"). Subsequent upgrades could include:
- Increasing salt size to 32 bytes for stronger randomness.
- Implementing Merkle trees for batch verification.
- Adding blockchain integration for on-chain verification.

### Testing Recommendations
- Test committing multiple secrets and verifying each with correct/incorrect data.
- Test persistence by restarting the tool and verifying existing commitments.
- Test invalid ID scenarios to ensure proper error handling.
- Verify that `commitments.json` is created and updated correctly.

### Security Notes
- UUIDs are generated securely using `uuid::Uuid::new_v4()`.
- Salt generation is 16 bytes; future versions will consider upgrading to 32 bytes for enhanced security.

---

## Version 0.1.2 - Enhanced Salt Randomness

### Overview
The tool has been upgraded to use increased salt size for stronger randomness and enhanced security against precomputation attacks. The salt size has been increased from 16 bytes to 32 bytes.

### Key Changes

#### 1. Salt Size Increase
- **Previous Implementation**: 16-byte salt (`[0u8; 16]`)
- **Updated Implementation**: 32-byte salt (`[0u8; 32]`)
- **Benefits**: 
  - Enhanced security against brute-force and rainbow table attacks
  - Increased entropy reduces likelihood of collisions
  - Aligns with industry best practices for cryptographic salt sizes

#### 2. Code Changes

##### lib.rs Updates
```rust
// Before:
let mut salt_bytes = [0u8; 16];

// After:
let mut salt_bytes = [0u8; 32];
```

#### 3. User Impact

##### Updated Outputs
- Salt hex strings are now longer (32 bytes = 64 hex characters instead of 32 hex characters)
- Salt input during reveal command now expects longer hex strings
- All other functionality remains unchanged

##### Backward Compatibility
- **Breaking Change**: Commitments created with version 0.1.1 (16-byte salt) cannot be verified with version 0.1.2 due to the salt size mismatch.
- Users with existing commitments should keep their `commitments.json` files separate or test before upgrading.
- Newly created commitments from v0.1.2 will not be compatible with v0.1.1.

#### 4. Security Improvements

##### Increased Entropy
- 32-byte salt provides 256 bits of entropy instead of 128 bits
- Stronger resistance to brute-force attacks
- Enhanced protection against dictionary-based attacks

##### Cryptographic Best Practices
- 32-byte salts are recommended by NIST for password hashing and similar cryptographic operations
- Provides margin for future security requirements

#### 5. Performance Considerations
- Minimal performance impact (negligible increase in randomness generation and hashing time)
- Slightly larger hex strings for storage and transmission
- JSON file size increase is proportional to number of commitments

### Testing Recommendations
- Verify that new commitments generate 64-character hex salt strings
- Test reveal functionality with new 32-byte salts
- Confirm that old commitments from v0.1.1 cannot be verified (expected behavior)
- Validate salt randomness distribution across multiple commits

### Migration Notes
- If upgrading from v0.1.1, backup your `commitments.json` file before updating
- Old commitments will fail verification with the new version
- Consider creating fresh commitments with the updated version
- Document the version used when creating commitments for audit trails
