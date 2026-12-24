// The generic half of the Swift budget (decision 0006 D6.1): it bridges the
// C callback ABI to Swift concurrency and maps a failed status to a thrown
// error. It names no concept of any app. In the product this file is checked
// in; the declarations in SpikeIntents.swift are what a generator would emit.

import Foundation

struct DiogenesIntentError: Error, CustomLocalizedStringResourceConvertible {
    let status: UInt32
    let message: String

    var localizedStringResource: LocalizedStringResource {
        LocalizedStringResource(stringLiteral: message)
    }
}

private final class DiogenesIntentContinuation {
    let continuation: CheckedContinuation<String, Error>

    init(_ continuation: CheckedContinuation<String, Error>) {
        self.continuation = continuation
    }
}

private func diogenesString(_ bytes: DiogenesSpikeBytes) -> String {
    guard let pointer = bytes.ptr, bytes.len > 0 else { return "" }
    return String(decoding: UnsafeBufferPointer(start: pointer, count: bytes.len), as: UTF8.self)
}

enum DiogenesIntentsRuntime {
    static var abiVersion: UInt32 { diogenes_spike_intents_abi_version() }

    /// Sends one request into the Rust core and suspends until it answers.
    static func invoke(verb: String, argument: String) async throws -> String {
        try await withCheckedThrowingContinuation { (continuation: CheckedContinuation<String, Error>) in
            let context = Unmanaged.passRetained(DiogenesIntentContinuation(continuation)).toOpaque()
            let verbBytes = Array(verb.utf8)
            let argumentBytes = Array(argument.utf8)
            verbBytes.withUnsafeBufferPointer { verbBuffer in
                argumentBytes.withUnsafeBufferPointer { argumentBuffer in
                    diogenes_spike_intents_invoke(
                        DiogenesSpikeBytes(ptr: verbBuffer.baseAddress, len: verbBuffer.count),
                        DiogenesSpikeBytes(ptr: argumentBuffer.baseAddress, len: argumentBuffer.count),
                        context,
                        { context, status, result, message in
                            guard let context else { return }
                            let box = Unmanaged<DiogenesIntentContinuation>.fromOpaque(context).takeRetainedValue()
                            if status == 0 {
                                box.continuation.resume(returning: diogenesString(result))
                            } else {
                                box.continuation.resume(throwing: DiogenesIntentError(status: status, message: diogenesString(message)))
                            }
                        }
                    )
                }
            }
        }
    }
}
