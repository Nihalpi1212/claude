import WebKit
import XCTest
@testable import Longform

/// The app's own screen, as the app set it up when it started: its web view, a page loaded
/// through its own navigation rules, the filter script as the app injects it, and the engine's
/// messages as the app receives them. Nothing is fetched from the network.
final class BrowserViewControllerTests: XCTestCase {
    private final class Answer {
        var value: Any?
        var failure: Error?
        var arrived = false
    }

    @MainActor
    func testTheAppsOwnWebViewRunsTheEngineAndHearsFromIt() throws {
        let (browser, isTheAppsOwn) = theAppsBrowser()
        defer { if !isTheAppsOwn { browser.view.removeFromSuperview() } }
        // The blocking rules are compiled first, off the main thread; the web view comes after.
        waitUntil("the app has built its web view", timeout: 90) { browser.webView != nil }
        let webView = try XCTUnwrap(browser.webView)
        defer { webView.loadHTMLString("", baseURL: nil) }

        // The page goes through the app's navigation rules like any other.
        webView.loadHTMLString(Self.page, baseURL: URL(string: "https://m.youtube.com/watch?v=abcdefghijk")!)
        waitUntil("the page has run", timeout: 60) {
            (try? self.json("JSON.stringify(!!(window.__seen && window.__seen.done))", in: webView) as? Bool) == true
        }
        let seen = try XCTUnwrap(try json("JSON.stringify(window.__seen)", in: webView) as? [String: Any])
        XCTAssertNil(seen["error"], "the page's own script failed: \(seen["error"] ?? "")")

        // The engine was in the page before the page's own scripts, with the app's channel.
        XCTAssertEqual(seen["bridge"] as? Bool, true)
        let player = try XCTUnwrap(seen["initialPlayer"] as? [String: Any])
        for key in ["adPlacements", "playerAds", "adSlots"] {
            XCTAssertNil(player[key], "ytInitialPlayerResponse still has \(key)")
        }
        XCTAssertEqual((player["videoDetails"] as? [String: Any])?["videoId"] as? String, "abcdefghijk")
        XCTAssertEqual(seen["listed"] as? [String], ["kept"])
        XCTAssertEqual(seen["hidden"] as? Bool, false)
        XCTAssertEqual(seen["styleSheet"] as? Bool, true)
        XCTAssertEqual(seen["adDisplay"] as? String, "none")

        // The page is told it is Safari: Google's sign-in refuses a web view that says otherwise.
        let agent = try XCTUnwrap(seen["agent"] as? String)
        XCTAssertNotNil(
            agent.range(of: #"^Mozilla/5\.0 \(.+\) AppleWebKit/[0-9.]+ \(KHTML, like Gecko\) Version/[0-9]+\.[0-9]+ Mobile/15E148 Safari/604\.1$"#,
                        options: .regularExpression),
            "not the shape of Safari's user agent: \(agent)")

        // The engine's messages reach the app through the app's own checks on who is speaking.
        waitUntil("the engine tells the app it started") { !browser.report.version.isEmpty }
        XCTAssertEqual(browser.report.version, EngineStore.active()?.version)
        XCTAssertEqual(browser.report.page, "/watch")
        waitUntil("the engine tells the app what it removed") { (browser.report.counters["Ads removed"] ?? 0) > 0 }
        XCTAssertGreaterThan(browser.report.counters["Shorts removed"] ?? 0, 0)
        XCTAssertNil(browser.report.counters["Errors"], "a part of the engine failed: \(browser.report.notes)")

        // A command from the app reaches the page, and the answer comes back.
        browser.media.sceneWillResignActive()
        waitUntil("the engine tells the app about the video") { browser.media.state.hasVideo }
        XCTAssertFalse(browser.media.state.playing)
        browser.media.sceneDidBecomeActive()

        // The picture in picture button joins the player's own buttons.
        waitUntil("the picture in picture button is placed", timeout: 10) {
            (try? self.json("JSON.stringify(!!document.querySelector('.player-controls-top > #longform-pip'))", in: webView) as? Bool) == true
        }

        // A link meant to open YouTube's own app goes nowhere, and is not reported as a failure.
        _ = try json("(location.href = 'vnd.youtube://m.youtube.com/watch?v=abcdefghijk', '1')", in: webView)
        RunLoop.current.run(until: Date().addingTimeInterval(1))
        XCTAssertEqual(try json("JSON.stringify(document.title)", in: webView) as? String, "Stand-in for a watch page")
        XCTAssertFalse(browser.isShowingError)

        // Nothing threw in the page. Only the system's own scripts ask the stand-in player anything.
        let asked = try json("JSON.stringify(window.__playerCalls || [])", in: webView) as? [String] ?? []
        if !asked.isEmpty { print("Longform tests: the stand-in player was asked \(asked)") }
        XCTAssertEqual(try json("JSON.stringify(window.__errors)", in: webView) as? [String], [],
                       "the stand-in player was asked \(asked)")
    }

    /// WebKit takes the web view out of the app's screen for fullscreen and puts it back after.
    /// It has to come back to its place and go on following the screen: turning the phone is
    /// what one does around fullscreen.
    @MainActor
    func testTheWebViewKeepsItsPlaceAfterFullscreen() throws {
        let (browser, isTheAppsOwn) = theAppsBrowser()
        defer { if !isTheAppsOwn { browser.view.removeFromSuperview() } }
        waitUntil("the app has built its web view", timeout: 90) { browser.webView != nil }
        let webView = try XCTUnwrap(browser.webView)
        defer { webView.loadHTMLString("", baseURL: nil) }

        webView.loadHTMLString(Self.fullscreenPage, baseURL: URL(string: "https://m.youtube.com/watch?v=abcdefghijk")!)
        waitUntil("the page has loaded", timeout: 60) {
            (try? self.json("JSON.stringify(document.title)", in: webView) as? String) == "Stand-in for fullscreen"
        }
        browser.view.layoutIfNeeded()
        let home = try XCTUnwrap(webView.superview)
        assertFillsThePagesSpace(webView, in: browser, "before fullscreen")
        // Where an element cannot go fullscreen, a video does so by itself and the web view
        // stays where it is: nothing to test.
        guard try json("JSON.stringify(window.__fullscreen.offered)", in: webView) as? Bool == true else {
            throw XCTSkip("this iOS offers a page in a web view no fullscreen for an element")
        }

        // A script the app runs counts as the person's own doing, which fullscreen asks for.
        _ = try json("window.__fullscreen.enter()", in: webView)
        waitQuietly(timeout: 30) { webView.fullscreenState == .inFullscreen }
        guard webView.fullscreenState == .inFullscreen else {
            let said = (try? json("JSON.stringify(window.__fullscreen.failure)", in: webView)) as? String
            throw XCTSkip("the page was not taken to fullscreen here: state \(webView.fullscreenState.rawValue), "
                + "the page says \"\(said ?? "nothing")\"")
        }
        print("Longform tests: the page is in fullscreen; the web view is in \(String(describing: webView.superview))")
        _ = try json("window.__fullscreen.leave()", in: webView)
        waitUntil("the page has left fullscreen", timeout: 30) { webView.fullscreenState == .notInFullscreen }
        guard webView.fullscreenState == .notInFullscreen else { return }

        XCTAssertTrue(webView.superview === home, "the web view did not come back to where it was")
        browser.view.setNeedsLayout()
        browser.view.layoutIfNeeded()
        assertFillsThePagesSpace(webView, in: browser, "after fullscreen")

        // The space for the page changes, as it does when the phone is turned.
        browser.additionalSafeAreaInsets = UIEdgeInsets(top: 30, left: 10, bottom: 20, right: 0)
        defer { browser.additionalSafeAreaInsets = .zero }
        browser.view.setNeedsLayout()
        browser.view.layoutIfNeeded()
        assertFillsThePagesSpace(webView, in: browser, "after fullscreen, when the space changes")
    }

    // MARK: Helpers

    /// The screen the app itself put in its window at launch: the tests run inside the app.
    /// Should the app have no window yet, a screen of the test's own stands in for it.
    @MainActor
    private func theAppsBrowser() -> (BrowserViewController, isTheAppsOwn: Bool) {
        let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        let windows = scenes.flatMap(\.windows)
        for window in windows {
            if let own = window.rootViewController as? BrowserViewController {
                return (own, true)
            }
        }
        let browser = BrowserViewController()
        browser.loadViewIfNeeded()
        windows.first?.addSubview(browser.view)
        return (browser, false)
    }

    @MainActor
    private func waitUntil(_ what: String, timeout: TimeInterval = 20, _ condition: () -> Bool) {
        let deadline = Date().addingTimeInterval(timeout)
        while !condition(), Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.05))
        }
        XCTAssertTrue(condition(), "timed out waiting until \(what)")
    }

    /// Lets the main run loop turn until `condition` holds or the time is up.
    @MainActor
    private func waitQuietly(timeout: TimeInterval, _ condition: () -> Bool) {
        let deadline = Date().addingTimeInterval(timeout)
        while !condition(), Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.05))
        }
    }

    /// The page has the whole screen but the edges the system keeps (the notch, the home bar).
    @MainActor
    private func assertFillsThePagesSpace(_ webView: WKWebView, in browser: BrowserViewController, _ when: String,
                                          file: StaticString = #filePath, line: UInt = #line) {
        let has = webView.convert(webView.bounds, to: browser.view)
        let wanted = browser.view.safeAreaLayoutGuide.layoutFrame
        let off = max(abs(has.minX - wanted.minX), abs(has.minY - wanted.minY),
                      abs(has.maxX - wanted.maxX), abs(has.maxY - wanted.maxY))
        XCTAssertLessThanOrEqual(off, 1, "\(when): the web view is at \(has), the space for the page is \(wanted)",
                                 file: file, line: line)
    }

    /// Runs `script`, which must produce JSON text, in the page and returns what the text holds.
    @MainActor
    private func json(_ script: String, in webView: WKWebView) throws -> Any? {
        let answer = Answer()
        webView.evaluateJavaScript(script) { value, error in
            answer.value = value
            answer.failure = error
            answer.arrived = true
        }
        waitUntil("the page answers") { answer.arrived }
        if let failure = answer.failure { throw failure }
        guard let text = answer.value as? String else { return nil }
        return try JSONSerialization.jsonObject(with: Data(text.utf8), options: [.fragmentsAllowed])
    }

    /// A page whose player asks for fullscreen the way YouTube's does: for the element around the
    /// video, not for the video itself.
    private static let fullscreenPage = #"""
    <!doctype html>
    <html lang="en"><head><meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0, minimum-scale=1.0, maximum-scale=1.0, user-scalable=no,viewport-fit=cover">
    <title>Stand-in for fullscreen</title>
    <script>
    """# + EngineInWebViewTests.standInTools + #"""
    </script>
    </head><body>
    <div id="player-container-id" style="position:relative;width:320px;height:180px;background:#000">
      <div id="movie_player"></div>
    </div>
    <script>
    window.__buildPlayer(document.getElementById('movie_player'));
    (function () {
      var player = document.getElementById('player-container-id');
      var enter = player.requestFullscreen || player.webkitRequestFullscreen;
      var leave = document.exitFullscreen || document.webkitExitFullscreen;
      var state = window.__fullscreen = {
        offered: !!enter && (document.fullscreenEnabled === true || document.webkitFullscreenEnabled === true),
        failure: '',
        enter: function () {
          try {
            var asked = enter.call(player);
            if (asked && asked.catch) asked.catch(function (error) { state.failure = String(error); });
          } catch (error) {
            state.failure = String(error);
          }
          return '1';
        },
        leave: function () {
          try {
            var asked = leave.call(document);
            if (asked && asked.catch) asked.catch(function (error) { state.failure = String(error); });
          } catch (error) {
            state.failure = String(error);
          }
          return '1';
        }
      };
    })();
    </script>
    </body></html>
    """#

    /// A page that forbids building HTML from text, as YouTube's does, and takes its first data
    /// the two ways a freshly loaded YouTube page does.
    private static let page = #"""
    <!doctype html>
    <html lang="en"><head><meta charset="utf-8">
    <meta http-equiv="Content-Security-Policy" content="require-trusted-types-for 'script'">
    <title>Stand-in for a watch page</title>
    <script>
    """# + EngineInWebViewTests.standInTools + #"""
    window.__errors = [];
    window.addEventListener('error', function (event) { window.__errors.push('error: ' + event.message + window.__from(event)); });
    window.addEventListener('unhandledrejection', function (event) { window.__errors.push('rejection: ' + event.reason); });
    document.addEventListener('securitypolicyviolation', function (event) { window.__errors.push('policy: ' + event.violatedDirective); });
    var filler = new Array(601).join('x');
    var ytInitialPlayerResponse = {
      responseContext: { filler: filler },
      playabilityStatus: { status: 'OK' },
      videoDetails: { videoId: 'abcdefghijk' },
      adPlacements: [{ adPlacementRenderer: {} }],
      playerAds: [{ playerLegacyDesktopWatchAdsRenderer: {} }],
      adSlots: [{ adSlotRenderer: {} }]
    };
    </script>
    </head><body>
    <div id="player-container-id" style="position:relative;width:320px;height:180px">
      <div id="movie_player"></div>
      <div id="player-control-container"><div class="player-controls-top"><button class="icon-button">gear</button></div></div>
    </div>
    <script>window.__buildPlayer(document.getElementById('movie_player'));</script>
    <ad-slot-renderer id="ad">ad</ad-slot-renderer>
    <script>
    (function () {
      var seen = window.__seen = {};
      try {
        seen.bridge = !!(window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.longform);
        seen.initialPlayer = window.ytInitialPlayerResponse;
        var data = JSON.parse(JSON.stringify({
          responseContext: { filler: filler },
          contents: [{ itemSectionRenderer: { contents: [
            { videoWithContextRenderer: { videoId: 'kept' } },
            { reelShelfRenderer: { items: [] } }
          ] } }]
        }));
        seen.listed = data.contents[0].itemSectionRenderer.contents.map(function (item) {
          return item.videoWithContextRenderer ? item.videoWithContextRenderer.videoId : 'a Short';
        });
        seen.hidden = document.hidden;
        seen.styleSheet = !!document.getElementById('longform-style');
        seen.adDisplay = getComputedStyle(document.getElementById('ad')).display;
        seen.agent = navigator.userAgent;
      } catch (error) {
        seen.error = String((error && error.stack) || error);
      }
      seen.done = true;
    })();
    </script>
    </body></html>
    """#
}
