import SwiftUI

@main
struct BlinkApp: App {
    @Environment(\.scenePhase) private var scenePhase
    @StateObject private var orchestrator = MeshOrchestrator()

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environmentObject(orchestrator)
        }
        .onChange(of: scenePhase) { newPhase in
            // Phase 3: Platform AFK & Heartbeat Interrupters (iOS ScenePhase Hooks)
            switch newPhase {
            case .background:
                print("App entered background. Triggering AFK scorched earth monitor...")
                orchestrator.triggerAFKTimeout()
            case .inactive:
                print("App became inactive. Pausing non-essential rendering...")
            case .active:
                print("App became active. Resetting AFK heartbeat...")
                orchestrator.resetAFKTimeout()
            @unknown default:
                break
            }
        }
    }
}
