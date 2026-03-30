use sha2::{Sha256, Digest};
use rand::Rng;
use hex;

pub struct Commitment {
    salt: Vec<u8>,
    hash: Vec<u8>,
}

impl Commitment {
    // 1) Generating the salt and the hash
    pub fn new(secret: &str) -> Self{

        let secret = secret.trim();
        let secret_bytes = secret.as_bytes();

        // Generating salt to ensure the unpredictability in the commitment scheme
        let mut salt_bytes = [0u8; 32];
        rand::thread_rng().fill(&mut salt_bytes);

        // Generating the hash
        let result = Self::generate_hash(&secret_bytes, &salt_bytes);
        
        Self {
            salt: salt_bytes.to_vec(),
            hash: result,
        }
    }

    pub fn generate_hash(secret_bytes: &[u8], salt_bytes: &[u8]) -> Vec<u8> {
        let mut hasher = Sha256::new();

        hasher.update(secret_bytes);
        hasher.update(salt_bytes);
        let result = hasher.finalize().to_vec();
        
        result
    }

    pub fn get_salt_hex(&self) -> String {
        hex::encode(&self.salt)
    }

    pub fn get_hash_hex(&self) -> String {
        hex::encode(&self.hash)
    }

    pub fn verify(stored_hash: &String, secret_bytes: &[u8], salt_bytes: &[u8]) -> bool{
        let recomputed_hash  = Self::generate_hash(secret_bytes, salt_bytes);

        hex::encode(&recomputed_hash) == *stored_hash
    }
}