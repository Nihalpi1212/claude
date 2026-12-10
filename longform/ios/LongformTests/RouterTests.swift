import XCTest
@testable import Longform

final class RouterTests: XCTestCase {
    private func url(_ text: String) -> URL {
        URL(string: text)!
    }

    private func decide(_ address: String, mainFrame: Bool = true, hideShorts: Bool = true) -> Route {
        Router.decide(url: url(address), isMainFrame: mainFrame, hideShorts: hideShorts)
    }

    func testYouTubeLoadsInTheApp() {
        for address in [
            "https://m.youtube.com/",
            "https://www.youtube.com/watch?v=abcdefghijk",
            "https://youtube.com/@channel/videos",
            "https://m.youtube.com/results?search_query=shorts",
            "https://youtu.be/abcdefghijk",
        ] {
            XCTAssertEqual(decide(address), .allow, address)
        }
    }

    func testAShortOpensInTheNormalPlayer() {
        XCTAssertEqual(
            decide("https://m.youtube.com/shorts/abcdefghijk"),
            .rewrite(url("https://m.youtube.com/watch?v=abcdefghijk")))
        XCTAssertEqual(
            decide("https://www.youtube.com/shorts/abc-DEF_123?t=42&feature=share"),
            .rewrite(url("https://www.youtube.com/watch?v=abc-DEF_123&t=42")))
        // With the switch off, Shorts are YouTube's business.
        XCTAssertEqual(decide("https://m.youtube.com/shorts/abcdefghijk", hideShorts: false), .allow)
        // Not a video: nothing to rewrite to. The engine deals with the Shorts feed itself.
        XCTAssertEqual(decide("https://m.youtube.com/shorts/"), .allow)
        XCTAssertEqual(decide("https://m.youtube.com/shorts/abc%20defghi"), .allow)
        XCTAssertNil(Router.watchURL(forShortsURL: url("https://m.youtube.com/watch?v=abcdefghijk")))
        XCTAssertNil(Router.watchURL(forShortsURL: url("https://m.youtube.com/@channel/shorts")))
    }

    func testGoingBackOntoAShortDoesNotAddAPageAfterIt() {
        // Loading the video instead would shut the way back past the Short: every swipe back
        // would land on it and be sent forward again.
        let short = url("https://m.youtube.com/shorts/abcdefghijk")
        XCTAssertEqual(Router.decide(url: short, isMainFrame: true, hideShorts: true, isBackForward: true), .allow)
        XCTAssertEqual(
            Router.decide(url: short, isMainFrame: true, hideShorts: true, isBackForward: false),
            .rewrite(url("https://m.youtube.com/watch?v=abcdefghijk")))
        // Everything else is decided as it is for a link.
        XCTAssertEqual(
            Router.decide(url: url("https://example.com/"), isMainFrame: true, hideShorts: true, isBackForward: true),
            .external)
    }

    func testSignInStaysInTheApp() {
        for address in [
            "https://accounts.google.com/ServiceLogin?service=youtube",
            "https://accounts.google.co.in/accounts/SetSID",
            "https://accounts.google.com.au/accounts/SetSID",
            "https://consent.google.de/m?continue=https://m.youtube.com/",
            "https://www.google.com/sorry/index",
        ] {
            XCTAssertEqual(decide(address), .allow, address)
        }
    }

    func testOtherSitesOpenOutsideTheApp() {
        for address in [
            "https://example.com/",
            "https://notgoogle.com/",
            "https://google.example.com/",
            "https://google.com.example.io/",
            "https://youtube.com.example.com/",
            "https://notyoutube.com/",
        ] {
            XCTAssertEqual(decide(address), .external, address)
        }
    }

    func testFramesAndOtherSchemes() {
        // A frame inside the page loads what it needs, whatever the host.
        XCTAssertEqual(decide("https://example.com/frame", mainFrame: false), .allow)
        XCTAssertEqual(decide("about:blank"), .allow)
        XCTAssertEqual(decide("mailto:someone@example.com"), .external)
        XCTAssertEqual(decide("mailto:someone@example.com", mainFrame: false), .block)
        // "Open in the app": this is the app.
        XCTAssertEqual(decide("vnd.youtube://m.youtube.com/watch?v=abcdefghijk"), .block)
        XCTAssertEqual(decide("youtube://watch?v=abcdefghijk"), .block)
        XCTAssertEqual(decide("itms-apps://apps.apple.com/app/id544007664"), .block)
    }

    func testHosts() {
        XCTAssertTrue(Router.isYouTube("youtube.com"))
        XCTAssertTrue(Router.isYouTube("M.YouTube.com"))
        XCTAssertFalse(Router.isYouTube("youtube.com.example.com"))
        XCTAssertFalse(Router.isYouTube("fakeyoutube.com"))
        XCTAssertTrue(Router.isGoogle("google.com"))
        XCTAssertTrue(Router.isGoogle("accounts.google.co.uk"))
        XCTAssertFalse(Router.isGoogle("google.evil.com"))
        XCTAssertFalse(Router.isGoogle("evilgoogle.com"))
        XCTAssertFalse(Router.isGoogle("googleusercontent.com"))
    }

    func testLinksHandedToTheApp() {
        let watch = url("https://m.youtube.com/watch?v=abcdefghijk")
        XCTAssertEqual(Router.resolveDeepLink(url("longform://watch?v=abcdefghijk")), watch)
        XCTAssertEqual(Router.resolveDeepLink(url("https://youtu.be/abcdefghijk")), watch)
        XCTAssertEqual(Router.resolveDeepLink(url("longform://open?url=https%3A%2F%2Fyoutu.be%2Fabcdefghijk")), watch)
        XCTAssertEqual(
            Router.resolveDeepLink(url("http://www.youtube.com/playlist?list=PL123")),
            url("https://www.youtube.com/playlist?list=PL123"))
        XCTAssertEqual(Router.resolveDeepLink(url("longform://")), Router.home)
        XCTAssertEqual(Router.resolveDeepLink(url("longform://home")), Router.home)
        // The app's own scheme cannot be used to open another site inside the app.
        XCTAssertNil(Router.resolveDeepLink(url("longform://open?url=https%3A%2F%2Fexample.com%2F")))
        XCTAssertNil(Router.resolveDeepLink(url("longform://open?url=javascript%3Aalert(1)")))
        XCTAssertNil(Router.resolveDeepLink(url("longform://watch?v=no%20good")))
        XCTAssertNil(Router.resolveDeepLink(url("longform://something-else")))
        XCTAssertNil(Router.resolveDeepLink(url("https://example.com/watch?v=abcdefghijk")))
        XCTAssertNil(Router.resolveDeepLink(url("file:///etc/hosts")))
    }
}
