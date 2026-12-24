// The generated half of the Swift budget (decision 0006 D6.1), written by
// hand for the spike: one struct per action, whose perform() is a single
// call into the runtime, plus the AppShortcutsProvider.

import AppIntents
import Foundation

struct DiogenesSpikePingIntent: AppIntent {
    static let title: LocalizedStringResource = "Ping Diogenes Spike"
    static let description = IntentDescription("Asks the Diogenes spike app, which is written in Rust, to answer. Returns the text it answered with.")
    static let openAppWhenRun: Bool = false

    func perform() async throws -> some IntentResult & ReturnsValue<String> {
        let answer = try await DiogenesIntentsRuntime.invoke(verb: "ping", argument: "")
        return .result(value: answer)
    }
}

struct DiogenesSpikeCountEntriesIntent: AppIntent {
    static let title: LocalizedStringResource = "Count Archive Entries (Diogenes Spike)"
    static let description = IntentDescription("Hands an archive file to the Diogenes spike app, which is written in Rust, and returns what it says about it.")
    static let openAppWhenRun: Bool = false

    @Parameter(title: "Archive")
    var archive: IntentFile

    func perform() async throws -> some IntentResult & ReturnsValue<String> {
        let path = archive.fileURL?.path ?? archive.filename
        let answer = try await DiogenesIntentsRuntime.invoke(verb: "count-entries", argument: path)
        return .result(value: answer)
    }
}

struct DiogenesSpikeShortcuts: AppShortcutsProvider {
    static var appShortcuts: [AppShortcut] {
        AppShortcut(
            intent: DiogenesSpikePingIntent(),
            phrases: ["Ping \(.applicationName)"],
            shortTitle: "Ping",
            systemImageName: "archivebox"
        )
    }
}
