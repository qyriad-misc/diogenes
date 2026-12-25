// The control for S3: the same kind of action, in an ordinary Swift app that
// Xcode's own build system builds and signs ad hoc. If Shortcuts can run this
// one and not the Rust app's, the way the Rust app is built is at fault. If
// it can run neither, the fault is in what they share: the signature.

import AppIntents
import AppKit

struct ControlPingIntent: AppIntent {
    static let title: LocalizedStringResource = "Ping Diogenes Control"
    static let openAppWhenRun: Bool = false

    func perform() async throws -> some IntentResult & ReturnsValue<String> {
        .result(value: "pong from the Xcode-built control, pid \(ProcessInfo.processInfo.processIdentifier)")
    }
}

@main
enum ControlApp {
    @MainActor
    static func main() {
        let app = NSApplication.shared
        app.setActivationPolicy(.regular)
        app.run()
    }
}
