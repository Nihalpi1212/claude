import Foundation

/// The user's choices. Stored in UserDefaults; the settings screen edits the same keys.
struct AppSettings: Equatable {
    enum Key {
        static let blockAds = "longform.blockAds"
        static let hideShorts = "longform.hideShorts"
        static let backgroundPlay = "longform.backgroundPlay"
        static let pipButton = "longform.pipButton"
        static let autoPip = "longform.autoPip"
        static let autoUpdateRules = "longform.autoUpdateRules"
        static let rulesURL = "longform.rulesURL"
        static let debug = "longform.debug"
        static let lastRulesCheck = "longform.lastRulesCheck"
        static let tipShown = "longform.tipShown"
    }

    /// Where a newer filter script is looked for: the owner's own repository. HEAD is the
    /// repository's default branch.
    static let defaultRulesURL =
        "https://raw.githubusercontent.com/Nihalpi1212/claude/HEAD/longform/engine/longform.user.js"

    var blockAds: Bool
    var hideShorts: Bool
    var backgroundPlay: Bool
    var pipButton: Bool
    var autoPip: Bool
    var autoUpdateRules: Bool
    var rulesURL: String
    var debug: Bool

    static func registerDefaults(_ defaults: UserDefaults = .standard) {
        defaults.register(defaults: [
            Key.blockAds: true,
            Key.hideShorts: true,
            Key.backgroundPlay: true,
            Key.pipButton: true,
            Key.autoPip: false,
            Key.autoUpdateRules: false,
            Key.rulesURL: defaultRulesURL,
            Key.debug: false,
        ])
    }

    static func load(_ defaults: UserDefaults = .standard) -> AppSettings {
        let storedURL = (defaults.string(forKey: Key.rulesURL) ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
        return AppSettings(
            blockAds: defaults.bool(forKey: Key.blockAds),
            hideShorts: defaults.bool(forKey: Key.hideShorts),
            backgroundPlay: defaults.bool(forKey: Key.backgroundPlay),
            pipButton: defaults.bool(forKey: Key.pipButton),
            autoPip: defaults.bool(forKey: Key.autoPip),
            autoUpdateRules: defaults.bool(forKey: Key.autoUpdateRules),
            rulesURL: storedURL.isEmpty ? defaultRulesURL : storedURL,
            debug: defaults.bool(forKey: Key.debug)
        )
    }

    /// What the engine is told. The names are the engine's own option names.
    var engineConfig: [String: Any] {
        [
            "host": "app",
            "blockAds": blockAds,
            "hideShorts": hideShorts,
            "backgroundPlay": backgroundPlay,
            "pipButton": pipButton,
            "autoPip": autoPip,
            "debug": debug,
        ]
    }
}
