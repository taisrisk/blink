use chacha20poly1305::{
    aead::{Aead, KeyInit, OsRng},
    ChaCha20Poly1305, Key, Nonce,
};
use hkdf::Hkdf;
use sha2::Sha256;
use x25519_dalek::{EphemeralSecret, PublicKey};

pub struct CryptoState {
    pub public_key: PublicKey,
}

impl CryptoState {
    pub fn new() -> (Self, EphemeralSecret) {
        let secret = EphemeralSecret::random_from_rng(OsRng);
        let public_key = PublicKey::from(&secret);
        (CryptoState { public_key }, secret)
    }

    pub fn derive_symmetric_cipher(secret: EphemeralSecret, client_pub_key_bytes: [u8; 32]) -> ChaCha20Poly1305 {
        let client_pub = PublicKey::from(client_pub_key_bytes);
        let shared_secret = secret.diffie_hellman(&client_pub);

        let hkdf = Hkdf::<Sha256>::new(None, shared_secret.as_bytes());
        let mut okm = [0u8; 32];
        hkdf.expand(b"blink-session", &mut okm).expect("HKDF expand failed");

        ChaCha20Poly1305::new(Key::from_slice(&okm))
    }
}

pub fn encrypt_payload_in_ram(
    cipher: &ChaCha20Poly1305,
    nonce_arr: [u8; 12],
    plaintext: &[u8],
) -> Result<Vec<u8>, chacha20poly1305::aead::Error> {
    let nonce = Nonce::from_slice(&nonce_arr);
    cipher.encrypt(nonce, plaintext)
}

pub fn decrypt_payload_in_ram(
    cipher: &ChaCha20Poly1305,
    nonce_arr: [u8; 12],
    ciphertext: &[u8],
) -> Result<Vec<u8>, chacha20poly1305::aead::Error> {
    let nonce = Nonce::from_slice(&nonce_arr);
    cipher.decrypt(nonce, ciphertext)
}
