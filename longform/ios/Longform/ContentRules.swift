import CryptoKit
import WebKit

/// Requests the page is never allowed to make: ad servers and ad reporting.
///
/// This is the smaller half of the ad blocking. YouTube serves its video ads from the same
/// hosts as its videos, so they cannot be told apart by address; the filter script deals with
/// those. The rules here stop the calls that only exist for ads.
@MainActor
enum ContentRules {
    /// The rules in WebKit's content-blocker format, as shipped in the app.
    static func source() -> String? {
        guard let url = Bundle.main.url(forResource: "ContentRules", withExtension: "json") else { return nil }
        return try? String(contentsOf: url, encoding: .utf8)
    }

    /// Changes whenever the rules change, so that an update of the app compiles them afresh.
    static func identifier(for source: String) -> String {
        let digest = SHA256.hash(data: Data(source.utf8))
        return "longform-" + digest.prefix(8).map { String(format: "%02x", $0) }.joined()
    }

    /// Hands over the compiled rules: from an earlier launch when there are any, otherwise by
    /// compiling them now. Hands over nil when that fails; the app then runs without them.
    /// The completion runs on the main queue.
    static func load(completion: @escaping (WKContentRuleList?) -> Void) {
        let store: WKContentRuleListStore? = WKContentRuleListStore.default()
        guard let rules = source(), let store else {
            NSLog("Longform: the blocking rules are missing from the app")
            completion(nil)
            return
        }
        let wanted = identifier(for: rules)
        store.lookUpContentRuleList(forIdentifier: wanted) { existing, _ in
            if let existing {
                DispatchQueue.main.async { completion(existing) }
                return
            }
            store.compileContentRuleList(forIdentifier: wanted, encodedContentRuleList: rules) { compiled, error in
                if let error {
                    NSLog("Longform: the blocking rules did not compile: \(error.localizedDescription)")
                }
                DispatchQueue.main.async {
                    completion(compiled)
                    if compiled != nil { removeOtherLists(keeping: wanted, in: store) }
                }
            }
        }
    }

    /// Compiled rules of earlier versions of the app are of no use any more.
    private static func removeOtherLists(keeping wanted: String, in store: WKContentRuleListStore) {
        store.getAvailableContentRuleListIdentifiers { identifiers in
            let all: [String] = identifiers ?? []
            for identifier in all where identifier != wanted && identifier.hasPrefix("longform-") {
                store.removeContentRuleList(forIdentifier: identifier) { _ in }
            }
        }
    }
}
