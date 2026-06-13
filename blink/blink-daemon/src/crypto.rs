use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use rand_core::OsRng;
use x25519_dalek::{EphemeralSecret, PublicKey};

/// Holds the ephemeral state strictly in RAM.
pub struct CryptoState {
    secret: EphemeralSecret,
    pub public_key: PublicKey,
}

impl CryptoState {
    pub fn new() -> Self {
        let secret = EphemeralSecret::random_from_rng(OsRng);
        let public_key = PublicKey::from(&secret);
        Self { secret, public_key }
    }

    /// Derives the symmetric ChaCha20-Poly1305 key using the client's public key
    pub fn derive_symmetric_cipher(self, client_pub_key_bytes: [u8; 32]) -> ChaCha20Poly1305 {
        let client_pub_key = PublicKey::from(client_pub_key_bytes);
        let shared_secret = self.secret.diffie_hellman(&client_pub_key);
        // Using the shared secret bytes directly as the 32-byte key for ChaCha20
        ChaCha20Poly1305::new(shared_secret.as_bytes().into())
    }
}

/// Decrypts a payload. The payload must never touch disk.
pub fn decrypt_payload_in_ram(
    cipher: &ChaCha20Poly1305,
    nonce_bytes: [u8; 12],
    ciphertext: &[u8],
) -> Result<Vec<u8>, chacha20poly1305::aead::Error> {
    let nonce = Nonce::from(nonce_bytes);
    cipher.decrypt(&nonce, ciphertext)
}

/// Encrypts a payload.
pub fn encrypt_payload_in_ram(
    cipher: &ChaCha20Poly1305,
    nonce_bytes: [u8; 12],
    plaintext: &[u8],
) -> Result<Vec<u8>, chacha20poly1305::aead::Error> {
    let nonce = Nonce::from(nonce_bytes);
    cipher.encrypt(&nonce, plaintext)
}
