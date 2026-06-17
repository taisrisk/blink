import SwiftUI

struct ContentView: View {
    @StateObject private var orchestrator = MeshOrchestrator()
    @State private var token = ""
    @State private var prompt = ""
    @State private var chatLog: [String] = []

    var body: some View {
        ZStack {
            Color.black.edgesIgnoringSafeArea(.all)

            VStack {
                Text("blink")
                    .font(.system(size: 48, weight: .ultraLight))
                    .foregroundColor(.white)
                    .padding(.top, 40)

                Text("Phase 4 Resilience Mesh - iOS")
                    .font(.system(size: 10, weight: .bold, design: .monospaced))
                    .foregroundColor(Color(red: 1.0, green: 0.99, blue: 0.78))
                    .padding(.bottom, 20)

                if !orchestrator.isConnected {
                    VStack(spacing: 20) {
                        SecureField("Vast API Token", text: $token)
                            .padding()
                            .background(Color(white: 0.1))
                            .cornerRadius(8)
                            .foregroundColor(.white)
                            .font(.system(size: 14, design: .monospaced))

                        Button(action: {
                            orchestrator.generateKeys()
                            orchestrator.connectAndHandshake(vastToken: token) { success in
                                if success {
                                    chatLog.append("Connected securely to Mesh Node.")
                                }
                            }
                        }) {
                            Text("Deploy Ephemeral Node")
                                .font(.system(size: 14, weight: .bold))
                                .foregroundColor(Color(red: 1.0, green: 0.99, blue: 0.78))
                                .frame(maxWidth: .infinity)
                                .padding()
                                .background(Color(white: 0.1))
                                .cornerRadius(8)
                        }

                        Text(orchestrator.statusMessage)
                            .font(.system(size: 10, design: .monospaced))
                            .foregroundColor(.gray)
                    }
                    .padding(.horizontal, 30)
                } else {
                    ScrollView {
                        VStack(alignment: .leading, spacing: 10) {
                            ForEach(chatLog, id: \.self) { log in
                                Text(log)
                                    .font(.system(size: 12, design: .monospaced))
                                    .foregroundColor(.white)
                                    .padding()
                                    .background(Color(white: 0.1))
                                    .cornerRadius(8)
                            }
                        }
                        .padding()
                    }

                    HStack {
                        TextField("Prompt...", text: $prompt)
                            .padding()
                            .background(Color(white: 0.1))
                            .cornerRadius(8)
                            .foregroundColor(.white)

                        Button("SEND") {
                            guard !prompt.isEmpty else { return }
                            let currentPrompt = prompt
                            chatLog.append("User: \(currentPrompt)")
                            prompt = ""

                            orchestrator.sendPrompt(promptText: currentPrompt) { response in
                                if let resp = response {
                                    chatLog.append("Daemon: \(resp)")
                                } else {
                                    chatLog.append("Daemon: [Encryption/Stream Failure]")
                                }
                            }
                        }
                        .padding()
                        .background(Color(white: 0.1))
                        .foregroundColor(Color(red: 1.0, green: 0.99, blue: 0.78))
                        .cornerRadius(8)
                    }
                    .padding()
                }

                Spacer()
            }
        }
    }
}

struct ContentView_Previews: PreviewProvider {
    static var previews: some View {
        ContentView()
    }
}
