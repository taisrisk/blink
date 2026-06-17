import SwiftUI

struct ContentView: View {
    @EnvironmentObject var orchestrator: MeshOrchestrator
    @State private var vastToken: String = ""

    // Phase 3: High-Contrast Visual Interface tokens
    let bgPrimary = Color(red: 0, green: 0, blue: 0) // #000000
    let textPrimary = Color(red: 1, green: 1, blue: 1) // #FFFFFF
    let accentPrimary = Color(red: 1.0, green: 0.992, blue: 0.780) // #fffdc7

    var body: some View {
        ZStack {
            bgPrimary.edgesIgnoringSafeArea(.all)

            VStack {
                Text("blink")
                    .font(.system(size: 40, weight: .light, design: .default))
                    .foregroundColor(textPrimary)
                    .padding(.top, 40)

                Text("PHASE 4 ORCHESTRATION MESH")
                    .font(.caption)
                    .foregroundColor(Color.gray)
                    .tracking(2.0)
                    .padding(.bottom, 40)

                if orchestrator.connectionStatus == "idle" {
                    VStack(alignment: .leading, spacing: 20) {
                        Text("Vast.ai API Token")
                            .font(.caption)
                            .bold()
                            .foregroundColor(.gray)

                        SecureField("Enter strictly volatile token", text: $vastToken)
                            .padding()
                            .background(Color(white: 0.1))
                            .cornerRadius(8)
                            .foregroundColor(accentPrimary)

                        Button(action: {
                            orchestrator.vastToken = vastToken
                            orchestrator.activeInstanceId = "12345" // Mock for UI compilation
                            orchestrator.connectionStatus = "connected"
                            orchestrator.resetAFKTimeout()
                        }) {
                            Text("DEPLOY EPHEMERAL NODE")
                                .font(.subheadline)
                                .bold()
                                .frame(maxWidth: .infinity)
                                .padding()
                                .background(Color(white: 0.1))
                                .foregroundColor(accentPrimary)
                                .cornerRadius(8)
                        }
                    }
                    .padding(24)
                    .background(Color(white: 0.05))
                    .cornerRadius(16)
                    .overlay(
                        RoundedRectangle(cornerRadius: 16)
                            .stroke(Color(white: 0.2), lineWidth: 1)
                    )
                    .padding(.horizontal, 20)
                } else {
                    VStack {
                        Image(systemName: "checkmark.circle")
                            .font(.system(size: 60))
                            .foregroundColor(accentPrimary)
                            .padding()
                        Text("Mesh Connected")
                            .font(.headline)
                            .foregroundColor(textPrimary)

                        ScrollView {
                            ForEach(orchestrator.chatLog, id: \.self) { log in
                                Text(log)
                                    .font(.caption)
                                    .foregroundColor(accentPrimary)
                                    .padding()
                            }
                        }
                    }
                }

                Spacer()
            }
        }
    }
}

struct ContentView_Previews: PreviewProvider {
    static var previews: some View {
        ContentView()
            .environmentObject(MeshOrchestrator())
    }
}
