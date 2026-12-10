import Foundation

/// What to do with a URL the page wants to go to.
enum Route: Equatable {
    /// Load it in the web view.
    case allow
    /// Load this other URL instead.
    case rewrite(URL)
    /// Hand it to Safari (or Mail, Phone).
    case external
    /// Drop it.
    case block
}

enum Router {
    static let home = URL(string: "https://m.youtube.com/")!

    /// `isBackForward`: the person is going back or forward through pages they have been on.
    static func decide(url: URL, isMainFrame: Bool, hideShorts: Bool, isBackForward: Bool = false) -> Route {
        guard let scheme = url.scheme?.lowercased() else { return .block }
        switch scheme {
        case "http", "https":
            break
        case "about", "blob", "data":
            return .allow
        case "mailto", "tel", "sms", "facetime", "facetime-audio":
            return isMainFrame ? .external : .block
        default:
            // vnd.youtube:, youtube:, intent:, itms-apps: and the like. The site uses them for
            // "Open app"; this app is the app.
            return .block
        }
        // Frames inside the page (sign-in checks, consent, captchas) load what they need.
        guard isMainFrame else { return .allow }
        guard let host = url.host?.lowercased() else { return .block }

        if isYouTube(host) {
            if hideShorts, let target = watchURL(forShortsURL: url) {
                // A Shorts address that is already among the pages gone through: loading the
                // video instead would add a page after it, and every way back would lead onto
                // it again. It is let through, and the video is put in its place there (by the
                // engine as the page starts, or else by the app once the address is reached).
                return isBackForward ? .allow : .rewrite(target)
            }
            return .allow
        }
        if host == "youtu.be" || isGoogle(host) {
            return .allow
        }
        return .external
    }

    static func isYouTube(_ host: String) -> Bool {
        let host = host.lowercased()
        return host == "youtube.com" || host.hasSuffix(".youtube.com")
    }

    /// Sign-in, consent and the "unusual traffic" check live on Google's own hosts, including
    /// country ones such as accounts.google.co.in, which sign-in bounces through.
    static func isGoogle(_ host: String) -> Bool {
        let labels = host.lowercased().split(separator: ".").map(String.init)
        guard let index = labels.lastIndex(of: "google") else { return false }
        let suffix = labels[(index + 1)...]
        switch suffix.count {
        case 1:
            // google.com, google.de
            return suffix.allSatisfy { (2...3).contains($0.count) }
        case 2:
            // google.co.uk, google.com.au
            return ["co", "com"].contains(suffix.first ?? "") && (suffix.last?.count ?? 0) == 2
        default:
            return false
        }
    }

    /// `/shorts/<id>` plays in the Shorts player. The same video plays in the normal player at
    /// `/watch?v=<id>`.
    static func watchURL(forShortsURL url: URL) -> URL? {
        let parts = url.pathComponents.filter { $0 != "/" }
        guard parts.count >= 2, parts[0].lowercased() == "shorts" else { return nil }
        let id = parts[1]
        guard isVideoID(id) else { return nil }
        var components = URLComponents()
        components.scheme = "https"
        components.host = url.host ?? "m.youtube.com"
        components.path = "/watch"
        var items = [URLQueryItem(name: "v", value: id)]
        if let start = URLComponents(url: url, resolvingAgainstBaseURL: false)?.queryItems?.first(where: { $0.name == "t" }) {
            items.append(start)
        }
        components.queryItems = items
        return components.url
    }

    static func isVideoID(_ text: String) -> Bool {
        guard (6...20).contains(text.count) else { return false }
        return text.unicodeScalars.allSatisfy { scalar in
            (scalar.value < 128 && CharacterSet.alphanumerics.contains(scalar)) || scalar == "-" || scalar == "_"
        }
    }

    /// Turns a link handed to the app into a page to load. Only YouTube pages are accepted, so
    /// the `longform:` scheme cannot be used to open another site inside the app.
    ///
    ///     longform://watch?v=<id>
    ///     longform://open?url=<percent-encoded YouTube link>
    ///     https://youtu.be/<id>, https://www.youtube.com/...
    static func resolveDeepLink(_ url: URL) -> URL? {
        guard let scheme = url.scheme?.lowercased() else { return nil }
        if scheme == "http" || scheme == "https" {
            return normalised(url)
        }
        guard scheme == "longform", let components = URLComponents(url: url, resolvingAgainstBaseURL: false) else {
            return nil
        }
        let items = components.queryItems ?? []
        switch (components.host ?? "").lowercased() {
        case "watch":
            guard let id = items.first(where: { $0.name == "v" })?.value, isVideoID(id) else { return nil }
            return URL(string: "https://m.youtube.com/watch?v=\(id)")
        case "open":
            guard let value = items.first(where: { $0.name == "url" })?.value, let target = URL(string: value) else {
                return nil
            }
            return normalised(target)
        case "", "home":
            return home
        default:
            return nil
        }
    }

    private static func normalised(_ url: URL) -> URL? {
        guard let scheme = url.scheme?.lowercased(), scheme == "http" || scheme == "https",
              let host = url.host?.lowercased() else { return nil }
        if host == "youtu.be" {
            let id = url.pathComponents.filter { $0 != "/" }.first ?? ""
            guard isVideoID(id) else { return nil }
            return URL(string: "https://m.youtube.com/watch?v=\(id)")
        }
        guard isYouTube(host), var components = URLComponents(url: url, resolvingAgainstBaseURL: false) else {
            return nil
        }
        components.scheme = "https"
        return components.url
    }
}
