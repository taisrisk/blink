import _sodium from 'libsodium-wrappers';

export class BlinkCrypto {
    private static initialized = false;

    public static async init() {
        if (!this.initialized) {
            await _sodium.ready;
            this.initialized = true;
        }
    }

    public static generateKeyPair() {
        if (!this.initialized) throw new Error("BlinkCrypto not initialized");
        const keypair = _sodium.crypto_kx_keypair();
        return {
            publicKey: _sodium.to_base64(keypair.publicKey, _sodium.base64_variants.ORIGINAL),
            privateKey: _sodium.to_base64(keypair.privateKey, _sodium.base64_variants.ORIGINAL)
        };
    }

    public static deriveSharedSecret(clientPublicKey: Uint8Array, clientPrivateKey: Uint8Array, serverPublicKey: Uint8Array) {
        if (!this.initialized) throw new Error("BlinkCrypto not initialized");
        const keys = _sodium.crypto_kx_client_session_keys(clientPublicKey, clientPrivateKey, serverPublicKey);
        return keys.sharedTx;
    }

    public static encrypt(sharedSecret: Uint8Array, payload: string): { ciphertext: string, nonce: string } {
        if (!this.initialized) throw new Error("BlinkCrypto not initialized");
        const nonce = _sodium.randombytes_buf(_sodium.crypto_aead_chacha20poly1305_IETF_NPUBBYTES);
        const ciphertext = _sodium.crypto_aead_chacha20poly1305_ietf_encrypt(
            payload,
            null,
            null,
            nonce,
            sharedSecret
        );

        return {
            ciphertext: _sodium.to_base64(ciphertext, _sodium.base64_variants.ORIGINAL),
            nonce: _sodium.to_base64(nonce, _sodium.base64_variants.ORIGINAL)
        };
    }

    public static decrypt(sharedSecret: Uint8Array, nonceBase64: string, ciphertextBase64: string): string {
        if (!this.initialized) throw new Error("BlinkCrypto not initialized");
        const nonce = _sodium.from_base64(nonceBase64, _sodium.base64_variants.ORIGINAL);
        const ciphertext = _sodium.from_base64(ciphertextBase64, _sodium.base64_variants.ORIGINAL);

        const decrypted = _sodium.crypto_aead_chacha20poly1305_ietf_decrypt(
            null,
            ciphertext,
            null,
            nonce,
            sharedSecret
        );

        return _sodium.to_string(decrypted);
    }
}
