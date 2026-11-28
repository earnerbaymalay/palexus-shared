//! Cryptographic Utilities
//! Provides Ed25519 signing, verification, and key management.

use ed25519_dalek::{SigningKey, VerifyingKey, Signature, Signer, Verifier};
use rand::rngs::OsRng;
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use sha2::{Sha256, Digest};
use crate::error::{Result, CryptoError};

const PUBLIC_TAG: &str = "PUBLIC KEY";
const PRIVATE_TAG: &str = "PRIVATE KEY";

/// Ed25519 key pair for signing and verification
#[derive(Debug, Clone)]
pub struct KeyPair {
    pub signing_key: SigningKey,
    pub verifying_key: VerifyingKey,
}

impl KeyPair {
    /// Generate a new random key pair
    pub fn generate() -> Self {
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        Self { signing_key, verifying_key }
    }

    /// Create a key pair from a seed (32 bytes)
    pub fn from_seed(seed: &[u8; 32]) -> Self {
        let signing_key = SigningKey::from_bytes(seed);
        let verifying_key = signing_key.verifying_key();
        Self { signing_key, verifying_key }
    }

    /// Create a key pair from raw signing key bytes
    pub fn from_signing_key_bytes(bytes: &[u8; 32]) -> Self {
        let signing_key = SigningKey::from_bytes(bytes);
        let verifying_key = signing_key.verifying_key();
        Self { signing_key, verifying_key }
    }

    /// Get the signing key as bytes
    pub fn signing_key_bytes(&self) -> [u8; 32] {
        self.signing_key.to_bytes()
    }

    /// Get the verifying key as bytes
    pub fn verifying_key_bytes(&self) -> [u8; 32] {
        self.verifying_key.to_bytes()
    }

    /// Sign a message
    pub fn sign(&self, message: &[u8]) -> Signature {
        self.signing_key.sign(message)
    }

    /// Verify a signature
    pub fn verify(&self, message: &[u8], signature: &Signature) -> Result<()> {
        verify_signature(&self.verifying_key, message, signature)
    }

    /// Export verifying key as a PEM-like block (raw 32 bytes, base64).
    pub fn verifying_key_to_pem(&self) -> String {
        to_pem(PUBLIC_TAG, &self.verifying_key.to_bytes())
    }

    /// Export signing key as a PEM-like block (keep secret!).
    pub fn signing_key_to_pem(&self) -> String {
        to_pem(PRIVATE_TAG, &self.signing_key.to_bytes())
    }

    /// Parse a key pair from [`KeyPair::signing_key_to_pem`] output.
    pub fn from_pem(pem: &str) -> Result<Self> {
        Ok(Self::from_signing_key_bytes(&from_pem(PRIVATE_TAG, pem)?))
    }
}

/// Parse a verifying key from [`KeyPair::verifying_key_to_pem`] output.
pub fn verifying_key_from_pem(pem: &str) -> Result<VerifyingKey> {
    VerifyingKey::from_bytes(&from_pem(PUBLIC_TAG, pem)?)
        .map_err(|e| CryptoError::InvalidKeyFormat(e.to_string()).into())
}

/// Parse a 64-byte signature from hex.
pub fn signature_from_hex(hex_sig: &str) -> Result<Signature> {
    let hex_sig = hex_sig.trim();
    if hex_sig.len() != 128 || !hex_sig.is_ascii() {
        return Err(CryptoError::InvalidKeyFormat("signature must be 128 hex chars".into()).into());
    }
    let mut bytes = [0u8; 64];
    for (i, b) in bytes.iter_mut().enumerate() {
        *b = u8::from_str_radix(&hex_sig[i * 2..i * 2 + 2], 16)
            .map_err(|e| CryptoError::InvalidKeyFormat(e.to_string()))?;
    }
    Ok(Signature::from_bytes(&bytes))
}

/// Lowercase hex encoding (signatures, hashes).
pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn to_pem(tag: &str, bytes: &[u8; 32]) -> String {
    format!("-----BEGIN {tag}-----\n{}\n-----END {tag}-----\n", B64.encode(bytes))
}

fn from_pem(tag: &str, pem: &str) -> Result<[u8; 32]> {
    let (begin, end) = (format!("-----BEGIN {tag}-----"), format!("-----END {tag}-----"));
    let body = pem
        .trim()
        .strip_prefix(&begin)
        .and_then(|rest| rest.strip_suffix(&end))
        .ok_or_else(|| CryptoError::InvalidKeyFormat(format!("expected a {tag} block")))?;
    let bytes = B64
        .decode(body.split_whitespace().collect::<String>())
        .map_err(|e| CryptoError::InvalidKeyFormat(e.to_string()))?;
    bytes
        .try_into()
        .map_err(|_| CryptoError::InvalidKeyFormat("key must be 32 bytes".into()).into())
}

/// Verify a signature with a verifying key
pub fn verify_signature(
    verifying_key: &VerifyingKey,
    message: &[u8],
    signature: &Signature,
) -> Result<()> {
    verifying_key
        .verify(message, signature)
        .map_err(|e| CryptoError::Verification(e.to_string()).into())
}

/// Hash data with SHA-256
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher.finalize().into()
}

/// Hash data with BLAKE3
pub fn blake3_hash(data: &[u8]) -> [u8; 32] {
    *blake3::hash(data).as_bytes()
}

/// Generate a deterministic key pair from a seed phrase
pub fn key_pair_from_seed_phrase(seed_phrase: &str) -> KeyPair {
    let seed = blake3_hash(seed_phrase.as_bytes());
    KeyPair::from_seed(&seed)
}

/// Sign a JSON-serializable value
pub fn sign_json<T: serde::Serialize>(key_pair: &KeyPair, value: &T) -> Result<Signature> {
    let json = serde_json::to_vec(value)?;
    Ok(key_pair.sign(&json))
}

/// Verify a JSON-serializable value's signature
pub fn verify_json<T: serde::Serialize>(
    verifying_key: &VerifyingKey,
    value: &T,
    signature: &Signature,
) -> Result<()> {
    let json = serde_json::to_vec(value)?;
    verify_signature(verifying_key, &json, signature)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_pair_generation() {
        let kp = KeyPair::generate();
        assert_eq!(kp.signing_key_bytes().len(), 32);
        assert_eq!(kp.verifying_key_bytes().len(), 32);
    }

    #[test]
    fn test_sign_verify() {
        let kp = KeyPair::generate();
        let message = b"Hello, world!";
        let signature = kp.sign(message);
        assert!(kp.verify(message, &signature).is_ok());
    }

    #[test]
    fn test_sign_verify_json() {
        let kp = KeyPair::generate();
        let value = serde_json::json!({"test": "value", "number": 42});
        let signature = sign_json(&kp, &value).unwrap();
        assert!(verify_json(&kp.verifying_key, &value, &signature).is_ok());
    }

    #[test]
    fn test_deterministic_key_pair() {
        let kp1 = key_pair_from_seed_phrase("test seed phrase");
        let kp2 = key_pair_from_seed_phrase("test seed phrase");
        assert_eq!(kp1.signing_key_bytes(), kp2.signing_key_bytes());
        assert_eq!(kp1.verifying_key_bytes(), kp2.verifying_key_bytes());
    }

    #[test]
    fn pem_and_hex_round_trip() {
        let kp = KeyPair::generate();
        let restored = KeyPair::from_pem(&kp.signing_key_to_pem()).unwrap();
        assert_eq!(restored.verifying_key_bytes(), kp.verifying_key_bytes());
        let vk = verifying_key_from_pem(&kp.verifying_key_to_pem()).unwrap();
        let sig = signature_from_hex(&to_hex(&kp.sign(b"m").to_bytes())).unwrap();
        assert!(verify_signature(&vk, b"m", &sig).is_ok());
        assert!(verify_signature(&vk, b"tampered", &sig).is_err());
        assert!(KeyPair::from_pem(&kp.verifying_key_to_pem()).is_err(), "public block is not a private key");
    }

    #[test]
    fn test_sha256() {
        let hash = sha256(b"test");
        assert_eq!(hash.len(), 32);
    }

    #[test]
    fn test_blake3() {
        let hash = blake3_hash(b"test");
        assert_eq!(hash.len(), 32);
    }
}