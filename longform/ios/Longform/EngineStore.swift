import Foundation

/// The filter script that is injected into every YouTube page.
struct EngineSource {
    enum Origin: String {
        /// Shipped inside the app.
        case bundled
        /// Downloaded later from the rules address.
        case updated
    }

    let text: String
    let version: String
    let origin: Origin
}

enum EngineUpdateOutcome: Equatable {
    case updated(String)
    case upToDate(String)
}

enum EngineUpdateError: LocalizedError {
    case badAddress
    case notHTTPS
    case http(Int)
    case notTheEngine
    case tooLarge

    var errorDescription: String? {
        switch self {
        case .badAddress: return "The rules address is not a valid link."
        case .notHTTPS: return "The rules address must start with https://."
        case .http(let status): return "The server answered \(status)."
        case .notTheEngine: return "The file at that address is not a Longform filter script."
        case .tooLarge: return "The file at that address is too large to be the filter script."
        }
    }
}

enum EngineStore {
    /// The app replaces this text in the script with the user's settings as JSON. A script
    /// without it is not accepted.
    static let configMarker = "/*__LONGFORM_CONFIG__*/{}"
    private static let maximumBytes = 2_000_000

    static func bundled() -> EngineSource? {
        guard let url = Bundle.main.url(forResource: "longform.user", withExtension: "js"),
              let text = try? String(contentsOf: url, encoding: .utf8),
              let version = validVersion(of: text) else {
            NSLog("Longform: the bundled filter script is missing or invalid")
            return nil
        }
        return EngineSource(text: text, version: version, origin: .bundled)
    }

    static var updatedFileURL: URL {
        let base = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        return base.appendingPathComponent("Longform", isDirectory: true).appendingPathComponent("longform.user.js")
    }

    /// The newer of the bundled script and a downloaded one.
    static func active() -> EngineSource? {
        let shipped = bundled()
        guard let text = try? String(contentsOf: updatedFileURL, encoding: .utf8),
              let version = validVersion(of: text) else {
            return shipped
        }
        if let shipped, compare(version, shipped.version) != .orderedDescending {
            // A newer app was installed over an older download.
            try? FileManager.default.removeItem(at: updatedFileURL)
            return shipped
        }
        return EngineSource(text: text, version: version, origin: .updated)
    }

    /// The version in the script's header, or nil when the text is not this script.
    static func validVersion(of text: String) -> String? {
        guard text.utf8.count <= maximumBytes,
              text.contains("// ==UserScript=="),
              text.contains(configMarker) else { return nil }
        var name: String?
        var version: String?
        for line in text.split(separator: "\n", maxSplits: 80, omittingEmptySubsequences: true).prefix(80) {
            let trimmed = line.trimmingCharacters(in: .whitespaces)
            if trimmed.hasPrefix("// @name ") || trimmed.hasPrefix("// @name\t") {
                name = name ?? String(trimmed.dropFirst("// @name".count)).trimmingCharacters(in: .whitespaces)
            } else if trimmed.hasPrefix("// @version") {
                version = version ?? String(trimmed.dropFirst("// @version".count)).trimmingCharacters(in: .whitespaces)
            } else if trimmed.hasPrefix("// ==/UserScript==") {
                break
            }
        }
        guard let name, name.hasPrefix("Longform"), let version, isVersion(version) else { return nil }
        return version
    }

    static func isVersion(_ text: String) -> Bool {
        let parts = text.split(separator: ".", omittingEmptySubsequences: false)
        return (1...4).contains(parts.count) && parts.allSatisfy { !$0.isEmpty && $0.count <= 6 && $0.allSatisfy(\.isASCIIDigit) }
    }

    /// Orders dotted versions by number: 0.10.0 is newer than 0.9.0.
    static func compare(_ a: String, _ b: String) -> ComparisonResult {
        let left = a.split(separator: ".").map { Int($0) ?? 0 }
        let right = b.split(separator: ".").map { Int($0) ?? 0 }
        for index in 0..<max(left.count, right.count) {
            let l = index < left.count ? left[index] : 0
            let r = index < right.count ? right[index] : 0
            if l != r { return l < r ? .orderedAscending : .orderedDescending }
        }
        return .orderedSame
    }

    /// The script as it is injected: the header's placeholder replaced by the settings.
    static func script(from source: EngineSource, settings: AppSettings) -> String {
        guard let data = try? JSONSerialization.data(withJSONObject: settings.engineConfig, options: [.sortedKeys]),
              let json = String(data: data, encoding: .utf8) else {
            return source.text
        }
        return source.text.replacingOccurrences(of: configMarker, with: json)
    }

    /// Fetches the script at `address` and keeps it if it is a newer version than the one in use.
    /// The completion runs on the main queue.
    static func update(from address: String, completion: @escaping (Result<EngineUpdateOutcome, Error>) -> Void) {
        let finish: (Result<EngineUpdateOutcome, Error>) -> Void = { result in
            DispatchQueue.main.async { completion(result) }
        }
        guard let url = URL(string: address.trimmingCharacters(in: .whitespacesAndNewlines)), url.host != nil else {
            finish(.failure(EngineUpdateError.badAddress))
            return
        }
        guard url.scheme?.lowercased() == "https" else {
            finish(.failure(EngineUpdateError.notHTTPS))
            return
        }
        var request = URLRequest(url: url, cachePolicy: .reloadIgnoringLocalCacheData, timeoutInterval: 20)
        request.setValue("text/plain, application/javascript, */*", forHTTPHeaderField: "Accept")
        let task = URLSession.shared.dataTask(with: request) { data, response, error in
            if let error {
                finish(.failure(error))
                return
            }
            let status = (response as? HTTPURLResponse)?.statusCode ?? 0
            guard status == 200, let data else {
                finish(.failure(EngineUpdateError.http(status)))
                return
            }
            guard data.count <= maximumBytes else {
                finish(.failure(EngineUpdateError.tooLarge))
                return
            }
            guard let text = String(data: data, encoding: .utf8), let version = validVersion(of: text) else {
                finish(.failure(EngineUpdateError.notTheEngine))
                return
            }
            let current = active()?.version ?? "0"
            guard compare(version, current) == .orderedDescending else {
                finish(.success(.upToDate(current)))
                return
            }
            do {
                let destination = updatedFileURL
                try FileManager.default.createDirectory(
                    at: destination.deletingLastPathComponent(), withIntermediateDirectories: true)
                try data.write(to: destination, options: .atomic)
                finish(.success(.updated(version)))
            } catch {
                finish(.failure(error))
            }
        }
        task.resume()
    }
}

private extension Character {
    var isASCIIDigit: Bool { isASCII && isNumber }
}
