import Foundation
import Combine

class MeshOrchestrator: ObservableObject {
    @Published var connectionStatus: String = "idle"
    @Published var chatLog: [String] = []

    private var afkTimer: Timer?
    private let afkTimeoutDuration: TimeInterval = 60.0 // Phase 3: 60 sec Idle Cutoff

    var vastToken: String = ""
    var activeInstanceId: String = ""

    func triggerAFKTimeout() {
        afkTimer?.invalidate()
        afkTimer = Timer.scheduledTimer(withTimeInterval: afkTimeoutDuration, repeats: false) { [weak self] _ in
            self?.executeScorchedEarth()
        }
    }

    func resetAFKTimeout() {
        afkTimer?.invalidate()
        triggerAFKTimeout()
    }

    // Phase 4: Client-Side Fallback Kill Switch (Out-of-band deletion API)
    func executeScorchedEarth() {
        print("AFK Limit hit. Firing Scorched Earth E2EE /teardown...")

        let outOfBandTimeout = 3.0 // Phase 4: 3-second execution window timer
        var teardownSucceeded = false

        // Pseudo-code for E2EE Socket Send
        // socket.send(encryptedTeardownPayload) { result in teardownSucceeded = true }

        DispatchQueue.main.asyncAfter(deadline: .now() + outOfBandTimeout) { [weak self] in
            guard let self = self else { return }
            if !teardownSucceeded {
                print("E2EE Teardown Timed out. Initiating hard Provider API Kill...")
                self.teardownProviderInstance()
            }
        }

        DispatchQueue.main.async {
            self.connectionStatus = "idle"
            self.chatLog.append("[SYSTEM] AFK Timeout. Mesh Severed.")
        }
    }

    // Phase 4: Direct DELETE block straight to the marketplace platform API
    private func teardownProviderInstance() {
        guard !activeInstanceId.isEmpty, !vastToken.isEmpty else {
            print("No active instance to kill.")
            return
        }

        let urlString = "https://console.vast.ai/api/v0/instances/\(activeInstanceId)/"
        guard let url = URL(string: urlString) else { return }

        var request = URLRequest(url: url)
        request.httpMethod = "DELETE"
        request.addValue("Bearer \(vastToken)", forHTTPHeaderField: "Authorization")

        let task = URLSession.shared.dataTask(with: request) { data, response, error in
            if let error = error {
                print("Hard Kill Failed: \(error.localizedDescription)")
                return
            }
            if let httpResponse = response as? HTTPURLResponse, (200...299).contains(httpResponse.statusCode) {
                print("Vast.ai API confirmed instance \(self.activeInstanceId) termination.")
            } else {
                print("Vast.ai API Kill returned error code.")
            }
        }
        task.resume()
    }
}
