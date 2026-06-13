use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use hkdf::Hkdf;
use rand_core::OsRng;
use sha2::Sha256;
use x25519_dalek::{EphemeralSecret, PublicKey};

/// Holds the ephemeral state strictly in RAM.
pub struct CryptoState {
    pub public_key: PublicKey,
}

impl CryptoState {
    pub fn new() -> (Self, EphemeralSecret) {
        let secret = EphemeralSecret::random_from_rng(OsRng);
        let public_key = PublicKey::from(&secret);
        (Self { public_key }, secret)
    }

    /// Derives the symmetric ChaCha20-Poly1305 key using the client's public key and HKDF
    pub fn derive_symmetric_cipher(secret: EphemeralSecret, client_pub_key_bytes: [u8; 32]) -> ChaCha20Poly1305 {
        let client_pub_key = PublicKey::from(client_pub_key_bytes);
        let shared_secret = secret.diffie_hellman(&client_pub_key);

        let hkdf = Hkdf::<Sha256>::new(None, shared_secret.as_bytes());
        let mut okm = [0u8; 32];
        hkdf.expand(b"blink-ephemeral-key", &mut okm).expect("HKDF expand failed");

        ChaCha20Poly1305::new(&okm.into())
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
