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

/// A second control, for S1: is AppKit's Move To panel shown for a document of
/// an ad-hoc signed app that is not in Rust? With CONTROL_FILE set, the app
/// opens that file as this document and asks for the panel.
final class ControlDocument: NSDocument {
    override class var autosavesInPlace: Bool { true }
    override func read(from data: Data, ofType typeName: String) throws {}
    override func data(ofType typeName: String) throws -> Data { Data() }
    override func makeWindowControllers() {
        let window = NSWindow(contentRect: NSRect(x: 120, y: 220, width: 560, height: 320), styleMask: [.titled, .closable, .resizable], backing: .buffered, defer: false)
        addWindowController(NSWindowController(window: window))
    }
}

@main
enum ControlApp {
    @MainActor
    static func main() {
        let app = NSApplication.shared
        app.setActivationPolicy(.regular)
        if let path = ProcessInfo.processInfo.environment["CONTROL_FILE"] {
            DispatchQueue.main.asyncAfter(deadline: .now() + 1) {
                do {
                    let document = try ControlDocument(contentsOf: URL(fileURLWithPath: path), ofType: "public.zip-archive")
                    NSDocumentController.shared.addDocument(document)
                    document.makeWindowControllers()
                    document.showWindows()
                    app.activate(ignoringOtherApps: true)
                    DispatchQueue.main.asyncAfter(deadline: .now() + 1) { document.move(nil) }
                } catch {
                    NSLog("control document: \(error)")
                }
            }
        }
        app.run()
    }
}
