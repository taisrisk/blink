import Foundation
import CryptoKit
import Combine

class MeshOrchestrator: ObservableObject {
    @Published var isConnected = false
    @Published var statusMessage = "Idle"
    @Published var activeIpAddress = ""

    private var privateKey: Curve25519.KeyAgreement.PrivateKey?
    private var publicKey: Curve25519.KeyAgreement.PublicKey?
    private var symmetricKey: SymmetricKey?

    func generateKeys() {
        privateKey = Curve25519.KeyAgreement.PrivateKey()
        publicKey = privateKey?.publicKey
    }

    func connectAndHandshake(vastToken: String, completion: @escaping (Bool) -> Void) {
        guard let publicKey = publicKey, let privateKey = privateKey else {
            self.statusMessage = "Error: Keys not generated."
            completion(false)
            return
        }

        self.statusMessage = "Simulating Vast API deployment..."
        // In a real app, we would make a Vast AI API call here and extract an IP.
        // For the sake of completing the prototype phase, we will assume a deployment returns an IP
        // To be implemented: actual Provider polling like VastAiProvider.ts in desktop

        // Let's assume an IP is retrieved. Since we don't have the swift-vast library implemented:
        self.activeIpAddress = "127.0.0.1" // Mocking for now, as Swift Vast deployer isn't fully written

        // Execute E2EE Handshake
        let url = URL(string: "http://\(activeIpAddress):3000/handshake")!
        var request = URLRequest(url: url)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")

        let clientPubHex = publicKey.rawRepresentation.map { String(format: "%02x", $0) }.joined()

        let body: [String: Any] = [
            "client_public_key": clientPubHex
        ]

        request.httpBody = try? JSONSerialization.data(withJSONObject: body)

        URLSession.shared.dataTask(with: request) { data, response, error in
            DispatchQueue.main.async {
                if let error = error {
                    self.statusMessage = "Handshake failed: \(error.localizedDescription)"
                    completion(false)
                    return
                }

                guard let data = data,
                      let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
                      let daemonPubHex = json["daemon_public_key"] as? String else {
                    self.statusMessage = "Invalid handshake response"
                    completion(false)
                    return
                }

                // Derive Shared Secret
                self.statusMessage = "Deriving Shared Secret via ECDH..."
                do {
                    // Convert hex to bytes
                    var daemonPubBytes = [UInt8]()
                    var startIndex = daemonPubHex.startIndex
                    while startIndex < daemonPubHex.endIndex {
                        let endIndex = daemonPubHex.index(startIndex, offsetBy: 2)
                        let byteString = String(daemonPubHex[startIndex..<endIndex])
                        if let byte = UInt8(byteString, radix: 16) {
                            daemonPubBytes.append(byte)
                        }
                        startIndex = endIndex
                    }

                    let daemonPublicKey = try Curve25519.KeyAgreement.PublicKey(rawRepresentation: daemonPubBytes)
                    let sharedSecret = try privateKey.sharedSecretFromKeyAgreement(with: daemonPublicKey)

                    // HKDF
                    self.symmetricKey = sharedSecret.hkdfDerivedSymmetricKey(
                        using: SHA256.self,
                        salt: Data(),
                        sharedInfo: Data(),
                        outputByteCount: 32
                    )

                    self.statusMessage = "E2EE Established. Injecting credentials..."
                    self.injectCredentials(token: vastToken, completion: completion)

                } catch {
                    self.statusMessage = "Crypto derivation failed: \(error)"
                    completion(false)
                }
            }
        }.resume()
    }

    private func injectCredentials(token: String, completion: @escaping (Bool) -> Void) {
        guard let symmetricKey = symmetricKey else {
            completion(false)
            return
        }

        let url = URL(string: "http://\(activeIpAddress):3000/stream")!
        var request = URLRequest(url: url)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")

        let payload = """
        {"type": "CREDENTIAL_INJECTION", "vast_token": "\(token)", "instance_id": "ios-instance-unknown"}
        """

        guard let payloadData = payload.data(using: .utf8) else {
            completion(false)
            return
        }

        do {
            let sealedBox = try ChaChaPoly.seal(payloadData, using: symmetricKey)
            let nonceHex = sealedBox.nonce.map { String(format: "%02x", $0) }.joined()
            let ciphertextHex = sealedBox.ciphertext.map { String(format: "%02x", $0) }.joined()
            let tagHex = sealedBox.tag.map { String(format: "%02x", $0) }.joined()

            let encryptedBody: [String: Any] = [
                "ciphertext": ciphertextHex,
                "nonce": nonceHex,
                "tag": tagHex
            ]

            request.httpBody = try JSONSerialization.data(withJSONObject: encryptedBody)

            URLSession.shared.dataTask(with: request) { data, response, error in
                DispatchQueue.main.async {
                    if let error = error {
                        self.statusMessage = "Credential injection failed: \(error.localizedDescription)"
                        completion(false)
                        return
                    }

                    self.isConnected = true
                    self.statusMessage = "Mesh Connected & Credentials Injected"
                    completion(true)
                }
            }.resume()

        } catch {
            self.statusMessage = "Encryption failed: \(error)"
            completion(false)
        }
    }

    func disconnect() {
        self.isConnected = false
        self.statusMessage = "Idle"
        self.symmetricKey = nil
    }
}

    func sendPrompt(promptText: String, completion: @escaping (String?) -> Void) {
        guard let symmetricKey = symmetricKey, isConnected else {
            completion(nil)
            return
        }

        let url = URL(string: "http://\(activeIpAddress):3000/stream")!
        var request = URLRequest(url: url)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")

        // Simulating the prompt format sent to daemon
        let enrichedPrompt = "{\\"context\\": \\"\\", \\"prompt\\": \\"\(promptText)\\", \\"mode\\": \\"single-agent\\"}"
        let payload = "{\"type\": \"ENCRYPTED_STREAM_REQUEST\", \"session_id\": \"ios_session\", \"payload\": \"\(enrichedPrompt.replacingOccurrences(of: "\"", with: "\\\""))\"}"

        guard let payloadData = payload.data(using: .utf8) else {
            completion(nil)
            return
        }

        do {
            let sealedBox = try ChaChaPoly.seal(payloadData, using: symmetricKey)
            let nonceHex = sealedBox.nonce.map { String(format: "%02x", $0) }.joined()
            let ciphertextHex = sealedBox.ciphertext.map { String(format: "%02x", $0) }.joined()
            let tagHex = sealedBox.tag.map { String(format: "%02x", $0) }.joined()

            let encryptedBody: [String: Any] = [
                "ciphertext": ciphertextHex,
                "nonce": nonceHex,
                "tag": tagHex
            ]

            request.httpBody = try JSONSerialization.data(withJSONObject: encryptedBody)

            URLSession.shared.dataTask(with: request) { data, response, error in
                DispatchQueue.main.async {
                    if let error = error {
                        self.statusMessage = "Prompt failed: \(error.localizedDescription)"
                        completion(nil)
                        return
                    }

                    // In a real stream we'd parse SSE. For prototype, we just read the first chunk.
                    // The swift stream parsing will be fully implemented later.
                    completion("Stream initialized... (Prototype iOS Native E2EE parser running)")
                }
            }.resume()

        } catch {
            self.statusMessage = "Prompt encryption failed: \(error)"
            completion(nil)
        }
    }
