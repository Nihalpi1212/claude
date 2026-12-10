import WebKit
import XCTest
@testable import Longform

/// Runs the filter script in this iOS version's own web view, injected the way the app injects
/// it, against a page that takes its data the ways YouTube's mobile site does. Nothing is fetched
/// from the network: the page's `fetch` is answered by a script of the test's.
final class EngineInWebViewTests: XCTestCase {
    /// Keeps what one test's page says. The tests share a web view, so a recorder hears nothing
    /// until its own page has said that it began: whatever the page before it still had to say
    /// is not this page's.
    private final class Recorder: NSObject, WKScriptMessageHandler {
        var fromEngine: [[String: Any]] = []
        var pageBegan = false
        var pageIsDone = false

        func userContentController(_ userContentController: WKUserContentController, didReceive message: WKScriptMessage) {
            if message.name == "test" {
                if message.body as? String == "begin" {
                    pageBegan = true
                    fromEngine = []
                    pageIsDone = false
                } else if pageBegan {
                    pageIsDone = true
                }
            } else if pageBegan, let body = message.body as? [String: Any] {
                fromEngine.append(body)
            }
        }

        func last(_ type: String) -> [String: Any]? {
            fromEngine.last { $0["type"] as? String == type }
        }
    }

    private final class Answer {
        var value: Any?
        var failure: Error?
        var arrived = false
    }

    private let everythingOn = AppSettings(
        blockAds: true,
        hideShorts: true,
        backgroundPlay: true,
        pipButton: true,
        autoPip: false,
        autoUpdateRules: false,
        rulesURL: AppSettings.defaultRulesURL,
        debug: false
    )

    // MARK: The tests

    @MainActor
    func testThePageGetsItsDataWithoutAdsOrShorts() throws {
        let recorder = Recorder()
        let webView = try makeWebView(settings: everythingOn, recorder: recorder)
        try load(Self.page, in: webView, recorder: recorder)

        let seen = try XCTUnwrap(try json("JSON.stringify(window.__seen)", in: webView) as? [String: Any])
        XCTAssertNil(seen["error"], "the page's own script failed: \(seen["error"] ?? "")")

        // The first player response, set by a script in the page.
        let initialPlayer = try XCTUnwrap(seen["initialPlayer"] as? [String: Any])
        assertNoAds(in: initialPlayer, "ytInitialPlayerResponse")
        XCTAssertEqual(initialPlayer["adBreakHeartbeatParams"] as? String, "Q0FBJTNE")

        // The first page data, set as JSON text and parsed by the page.
        let grid = dig(seen["initialData"], "contents", "singleColumnBrowseResultsRenderer", "tabs", 0,
                       "tabRenderer", "content", "richGridRenderer", "contents") as? [Any]
        XCTAssertEqual(ids(in: grid, "richItemRenderer", "content"), ["home1", "home2"])

        // fetch, read as text.
        let player = try XCTUnwrap(seen["player"] as? [String: Any])
        assertNoAds(in: player, "the player response")
        XCTAssertEqual(dig(player, "videoDetails", "videoId") as? String, "abcdefghijk")
        XCTAssertNotNil(player["streamingData"])

        // fetch, read as a stream: two parts, still separated by a line break.
        let watchText = try XCTUnwrap(seen["watchText"] as? String)
        XCTAssertEqual(watchText.components(separatedBy: ",\r\n").count, 2)
        let parts = try XCTUnwrap(try JSONSerialization.jsonObject(with: Data(watchText.utf8)) as? [Any])
        XCTAssertEqual(parts.count, 2)
        assertNoAds(in: try XCTUnwrap(dig(parts, 0, "playerResponse") as? [String: Any]), "the watch page's player response")
        let sections = dig(parts, 1, "watchNextResponse", "contents", "singleColumnWatchNextResults",
                           "results", "results", "contents") as? [Any]
        XCTAssertEqual(sections?.count, 1, "the section that held only an ad is gone")
        XCTAssertEqual(ids(in: dig(sections, 0, "itemSectionRenderer", "contents") as? [Any]), ["next1", "next2"])

        // fetch with a Request, read with json().
        let found = dig(seen["search"], "onResponseReceivedCommands", 0, "appendContinuationItemsAction",
                        "continuationItems", 0, "itemSectionRenderer", "contents") as? [Any]
        XCTAssertEqual(ids(in: found), ["found1", "found2"])
        XCTAssertEqual(seen["searchStatus"] as? Int, 200)
        XCTAssertEqual(seen["searchType"] as? String, "application/json; charset=UTF-8")

        // What failed, and what is not YouTube's API, pass through.
        XCTAssertEqual(seen["missingStatus"] as? Int, 404)
        XCTAssertEqual(seen["other"] as? String, "{\"adPlacements\":[1]}")

        // The page is never told it is hidden.
        XCTAssertEqual(seen["hidden"] as? Bool, false)
        XCTAssertEqual(seen["visibility"] as? String, "visible")
        XCTAssertEqual(seen["heard"] as? Int, 0)

        // What reaches the page as an element is hidden by the style sheet.
        XCTAssertEqual(seen["styleSheet"] as? Bool, true)
        XCTAssertEqual(seen["adDisplay"] as? String, "none")
        XCTAssertEqual(seen["shortDisplay"] as? String, "none")
        XCTAssertEqual(seen["shelfDisplay"] as? String, "none")
        XCTAssertEqual(seen["openAppDisplay"] as? String, "none")
        XCTAssertNotEqual(seen["videoDisplay"] as? String, "none")

        // The site's router is sent to the normal player.
        XCTAssertEqual(seen["navigateTo"] as? String, "/watch?v=abcdefghijk")
        XCTAssertEqual(seen["navigateVe"] as? Int, 3832)
        XCTAssertEqual(seen["navigateVideo"] as? String, "abcdefghijk")
        XCTAssertEqual(seen["linkTo"] as? String, "/watch?v=abcdefghijk&t=9")

        try assertNothingWentWrong(in: webView)
    }

    @MainActor
    func testTheEngineAndTheAppTalk() throws {
        let recorder = Recorder()
        let webView = try makeWebView(settings: everythingOn, recorder: recorder)
        try load(Self.page, in: webView, recorder: recorder)
        let engine = try XCTUnwrap(EngineStore.bundled())

        // The engine says it started, and on which page.
        let ready = try XCTUnwrap(recorder.last("ready"), "the engine did not report that it started")
        XCTAssertEqual(ready["version"] as? String, engine.version)
        XCTAssertEqual(ready["page"] as? String, "/watch")

        // It says what it removed, as numbers the settings screen can show.
        waitUntil("the engine reports what it removed") { recorder.last("stats") != nil }
        let counters = try XCTUnwrap(recorder.last("stats")?["counters"] as? [String: Any])
        XCTAssertGreaterThan((counters["Ads removed"] as? NSNumber)?.intValue ?? 0, 0)
        XCTAssertGreaterThan((counters["Shorts removed"] as? NSNumber)?.intValue ?? 0, 0)
        XCTAssertNil(counters["Errors"], "a part of the engine failed: \(recorder.last("stats")?["notes"] ?? "")")

        // A command from the app reaches the engine, and the engine answers with the video's state.
        let coordinator = MediaCoordinator()
        coordinator.webView = webView
        coordinator.sceneWillResignActive()
        waitUntil("the engine reports the video's state") { recorder.last("media") != nil }
        let media = try XCTUnwrap(recorder.last("media"))
        coordinator.update(from: media)
        XCTAssertEqual(coordinator.state, MediaCoordinator.State(hasVideo: true, playing: false, pictureInPicture: false))

        // The picture in picture button joins the player's own buttons.
        waitUntil("the picture in picture button is placed", timeout: 10) {
            (try? self.json("JSON.stringify(!!document.querySelector('.player-controls-top > #longform-pip'))", in: webView) as? Bool) == true
        }
        try assertNothingWentWrong(in: webView)
    }

    @MainActor
    func testWithEverySwitchOffThePageIsLeftAlone() throws {
        var settings = everythingOn
        settings.blockAds = false
        settings.hideShorts = false
        settings.backgroundPlay = false
        settings.pipButton = false
        let recorder = Recorder()
        let webView = try makeWebView(settings: settings, recorder: recorder)
        try load(Self.page, in: webView, recorder: recorder)

        let seen = try XCTUnwrap(try json("JSON.stringify(window.__seen)", in: webView) as? [String: Any])
        XCTAssertNil(seen["error"])
        let player = try XCTUnwrap(seen["player"] as? [String: Any])
        XCTAssertNotNil(player["adPlacements"])
        XCTAssertNotNil(player["playerAds"])
        let found = dig(seen["search"], "onResponseReceivedCommands", 0, "appendContinuationItemsAction",
                        "continuationItems", 0, "itemSectionRenderer", "contents") as? [Any]
        XCTAssertEqual(found?.count, 5)
        XCTAssertEqual(seen["heard"] as? Int, 1)
        XCTAssertNotEqual(seen["adDisplay"] as? String, "none")
        XCTAssertNotEqual(seen["shortDisplay"] as? String, "none")
        XCTAssertEqual(seen["navigateTo"] as? String, "/shorts/abcdefghijk")
        XCTAssertNotNil(recorder.last("ready"))
        try assertNothingWentWrong(in: webView)
    }

    // MARK: Helpers

    /// One web view for all of these tests, as the app has one for its whole life. (With a web
    /// view of its own for every test, each opened as the one before it was closed, the third
    /// one waited minutes for its process in every run in the iOS 27 simulator, and the second
    /// one half a minute in one run in the iOS 18 simulator.)
    @MainActor private static var shared: WKWebView?

    /// After the last of these tests the web view leaves the app's window. It is not closed.
    override class func tearDown() {
        MainActor.assumeIsolated {
            let webView = EngineInWebViewTests.shared
            webView?.removeFromSuperview()
        }
        super.tearDown()
    }

    /// The tests' web view, set up as the app sets its own up, plus the test's stand-in for the
    /// network. What is injected is the test's own: it is changed the way the app changes it
    /// when a setting changes, and the page loaded after that gets it. Nothing a page keeps
    /// outlasts the test run.
    @MainActor
    private func makeWebView(settings: AppSettings, recorder: Recorder) throws -> WKWebView {
        let engine = try XCTUnwrap(EngineStore.bundled(), "the filter script is missing from the app")
        let webView: WKWebView
        if let shared = Self.shared {
            webView = shared
        } else {
            let configuration = WKWebViewConfiguration()
            configuration.websiteDataStore = .nonPersistent()
            configuration.allowsInlineMediaPlayback = true
            webView = WKWebView(frame: CGRect(x: 0, y: 0, width: 390, height: 700), configuration: configuration)
            Self.shared = webView
        }
        let content = webView.configuration.userContentController
        content.removeAllUserScripts()
        content.removeAllScriptMessageHandlers()
        content.add(recorder, name: BrowserViewController.messageName)
        content.add(recorder, name: "test")
        content.addUserScript(WKUserScript(source: Self.network, injectionTime: .atDocumentStart, forMainFrameOnly: true))
        content.addUserScript(WKUserScript(
            source: EngineStore.script(from: engine, settings: settings),
            injectionTime: .atDocumentStart,
            forMainFrameOnly: true))
        // In a window, so that the page's timers run as they do on screen: from the first of
        // these tests to the last, as the app's own stays on screen.
        if webView.window == nil {
            let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
            scenes.flatMap(\.windows).first?.addSubview(webView)
        }
        return webView
    }

    @MainActor
    private func load(_ html: String, in webView: WKWebView, recorder: Recorder) throws {
        let address = URL(string: "https://m.youtube.com/watch?v=abcdefghijk")!
        let loading = Loading()
        webView.navigationDelegate = loading
        defer { webView.navigationDelegate = nil }
        webView.loadHTMLString(html, baseURL: address)
        // A page whose process is gone, or that has not even begun after this long, has nothing
        // to run in. The app loads its page again when that happens, and so does the test: once,
        // and it says so.
        waitQuietly(timeout: 20) { recorder.pageIsDone || loading.began || loading.lostItsProcess }
        if !recorder.pageIsDone, loading.lostItsProcess || !loading.began {
            print("Longform tests: the page had nothing to run in (\(loading.events)); loading it again")
            loading.events.append("loaded again")
            webView.loadHTMLString(html, baseURL: address)
        }
        waitQuietly(timeout: 60) { recorder.pageIsDone }
        guard recorder.pageIsDone else {
            let page = try? json("JSON.stringify({ seen: window.__seen || null, errors: window.__errors || null, "
                + "state: document.readyState, title: document.title, at: location.href })", in: webView)
            XCTFail("the page never finished. Loading: \(loading.events). The page: \(page ?? "does not answer")")
            throw XCTSkip("the page never finished; see the failure above")
        }
    }

    /// Nothing threw in the page, and nothing the site's rules forbid was done. What the
    /// stand-in player was asked is said too: only the system's own scripts ask it anything.
    @MainActor
    private func assertNothingWentWrong(in webView: WKWebView, line: UInt = #line) throws {
        let asked = try json("JSON.stringify(window.__playerCalls || [])", in: webView) as? [String] ?? []
        if !asked.isEmpty { print("Longform tests: the stand-in player was asked \(asked)") }
        XCTAssertEqual(try json("JSON.stringify(window.__errors)", in: webView) as? [String], [],
                       "the stand-in player was asked \(asked)", line: line)
    }

    /// What became of a page's loading, in order.
    private final class Loading: NSObject, WKNavigationDelegate {
        var events: [String] = []
        var began: Bool { events.contains("committed") }
        var lostItsProcess: Bool { events.last == "its process ended" }

        func webView(_ webView: WKWebView, didStartProvisionalNavigation navigation: WKNavigation!) {
            events.append("started")
        }

        func webView(_ webView: WKWebView, didCommit navigation: WKNavigation!) {
            events.append("committed")
        }

        func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
            events.append("finished")
        }

        func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
            events.append("failed: \(error.localizedDescription)")
        }

        func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
            events.append("failed before it began: \(error.localizedDescription)")
        }

        func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
            events.append("its process ended")
        }
    }

    /// Lets the main run loop turn until `condition` holds or the time is up.
    @MainActor
    private func waitQuietly(timeout: TimeInterval, _ condition: () -> Bool) {
        let deadline = Date().addingTimeInterval(timeout)
        while !condition(), Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.05))
        }
    }

    /// Lets the main run loop turn until `condition` holds.
    @MainActor
    private func waitUntil(_ what: String, timeout: TimeInterval = 20, _ condition: () -> Bool) {
        let deadline = Date().addingTimeInterval(timeout)
        while !condition(), Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.05))
        }
        XCTAssertTrue(condition(), "timed out waiting until \(what)")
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

    private func dig(_ value: Any?, _ path: Any...) -> Any? {
        var current = value
        for step in path {
            if let key = step as? String {
                current = (current as? [String: Any])?[key]
            } else if let index = step as? Int, let list = current as? [Any], list.indices.contains(index) {
                current = list[index]
            } else {
                return nil
            }
        }
        return current
    }

    /// The video ids of a list of items, in order. `wrappers` are the keys to go through first.
    private func ids(in items: [Any]?, _ wrappers: String...) -> [String] {
        (items ?? []).map { item in
            var current: Any? = item
            for wrapper in wrappers { current = (current as? [String: Any])?[wrapper] }
            return dig(current, "videoWithContextRenderer", "videoId") as? String ?? "?"
        }
    }

    private func assertNoAds(in response: [String: Any], _ what: String, line: UInt = #line) {
        for key in ["adPlacements", "playerAds", "adSlots"] {
            XCTAssertNil(response[key], "\(what) still has \(key)", line: line)
        }
    }

    // MARK: The stand-in for YouTube

    /// Runs before the engine, as the first script of the page: says that a new page has begun,
    /// answers `fetch` with responses shaped like YouTube's, and keeps a list of everything that
    /// went wrong in the page.
    private static let network = #"""
    (function () {
      try { window.webkit.messageHandlers.test.postMessage('begin'); } catch (error) {}
      var filler = new Array(601).join('x');
      function reel(id) {
        return {
          commandMetadata: { webCommandMetadata: { url: '/shorts/' + id, webPageType: 'WEB_PAGE_TYPE_SHORTS', rootVe: 37414 } },
          reelWatchEndpoint: { videoId: id }
        };
      }
      function video(id) {
        return { videoWithContextRenderer: { videoId: id, navigationEndpoint: { watchEndpoint: { videoId: id } } } };
      }
      function lockup(id) {
        return { shortsLockupViewModel: { entityId: id, onTap: { innertubeCommand: reel(id) } } };
      }
      var player = {
        responseContext: { filler: filler },
        playabilityStatus: { status: 'OK' },
        streamingData: { adaptiveFormats: [{ itag: 18 }] },
        videoDetails: { videoId: 'abcdefghijk' },
        adPlacements: [{ adPlacementRenderer: {} }],
        playerAds: [{ playerLegacyDesktopWatchAdsRenderer: {} }],
        adSlots: [{ adSlotRenderer: {} }],
        adBreakHeartbeatParams: 'Q0FBJTNE'
      };
      var next = {
        responseContext: { filler: filler },
        watchNextResponse: { contents: { singleColumnWatchNextResults: { results: { results: { contents: [
          { itemSectionRenderer: { contents: [{ adSlotRenderer: {} }] } },
          { itemSectionRenderer: { contents: [video('next1'), { reelShelfRenderer: { items: [lockup('short1')] } }, video('next2')] } }
        ] } } } } }
      };
      var search = {
        responseContext: { filler: filler },
        onResponseReceivedCommands: [{ appendContinuationItemsAction: { targetId: 'search-feed', continuationItems: [
          { itemSectionRenderer: { contents: [
            video('found1'),
            { gridShelfViewModel: { contents: [lockup('short2'), lockup('short3')] } },
            { adSlotRenderer: {} },
            { videoWithContextRenderer: { videoId: 'short4', shouldDisplayAsBigShortsSingleton: true, navigationEndpoint: reel('short4') } },
            video('found2')
          ] } },
          { continuationItemRenderer: {} }
        ] } }]
      };
      var initial = {
        responseContext: { filler: filler },
        contents: { singleColumnBrowseResultsRenderer: { tabs: [{ tabRenderer: { selected: true, content: { richGridRenderer: { contents: [
          { richItemRenderer: { content: video('home1') } },
          { richSectionRenderer: { content: { richShelfRenderer: { contents: [{ richItemRenderer: { content: lockup('short6') } }] } } } },
          { richItemRenderer: { content: { adSlotRenderer: {} } } },
          { richItemRenderer: { content: video('home2') } }
        ] } } } }] } }
      };
      var answers = {
        '/youtubei/v1/player': JSON.stringify(player),
        '/youtubei/v1/get_watch': '[' + JSON.stringify({ responseContext: { filler: filler }, playerResponse: player }) + ',\r\n' + JSON.stringify(next) + ']',
        '/youtubei/v1/search': JSON.stringify(search),
        '/other.json': '{"adPlacements":[1]}'
      };
      window.__site = { player: player, initialText: JSON.stringify(initial) };
      window.fetch = function (input) {
        var address = typeof input === 'string' ? input : input.url;
        var body = answers[new URL(address, location.href).pathname];
        if (body === undefined) return Promise.resolve(new Response('not found', { status: 404 }));
        return Promise.resolve(new Response(body, { status: 200, headers: { 'content-type': 'application/json; charset=UTF-8' } }));
      };
      window.__errors = [];
      window.addEventListener('error', function (event) { window.__errors.push('error: ' + event.message + window.__from(event)); });
      window.addEventListener('unhandledrejection', function (event) { window.__errors.push('rejection: ' + event.reason); });
      document.addEventListener('securitypolicyviolation', function (event) { window.__errors.push('policy: ' + event.violatedDirective); });
    })();
    """# + standInTools

    /// For every stand-in page of these tests. `__from` says which script an error came from:
    /// the system runs scripts of its own in YouTube's pages. `__buildPlayer` makes the player
    /// the way YouTube's own script does: the player element takes the calls YouTube's takes
    /// (and keeps what was asked of it), and only then is the video put in, two levels inside
    /// it. iOS 27 counts on both: the moment a video joins a YouTube page, a script of WebKit's
    /// own takes the video's parent's parent as the player and asks it for its caption tracks.
    static let standInTools = #"""

    (function () {
      window.__from = function (event) {
        var stack = event.error && event.error.stack ? String(event.error.stack).split('\n').slice(0, 5).join(' < ') : '';
        return ' @ ' + (event.filename || 'no file') + ':' + event.lineno + (stack ? ' [' + stack + ']' : '');
      };
      window.__playerCalls = [];
      window.__answer = function (player) {
        var answers = {
          getOption: function (module, option) { return option === 'tracklist' ? [] : {}; },
          getOptions: function () { return []; },
          setOption: function () {},
          loadModule: function () {},
          unloadModule: function () {},
          isSubtitlesOn: function () { return false; },
          toggleSubtitles: function () {},
          getPlayerState: function () { return 2; },
          getCurrentTime: function () { return 0; },
          getDuration: function () { return 0; },
          getVideoData: function () { return { video_id: 'abcdefghijk', title: 'Stand-in' }; }
        };
        Object.keys(answers).forEach(function (name) {
          player[name] = function () {
            window.__playerCalls.push(name + '(' + Array.prototype.slice.call(arguments).join(', ') + ')');
            return answers[name].apply(null, arguments);
          };
        });
      };
      window.__buildPlayer = function (player) {
        window.__answer(player);
        player.className = 'html5-video-player';
        var container = document.createElement('div');
        container.className = 'html5-video-container';
        var video = document.createElement('video');
        video.className = 'video-stream html5-main-video';
        video.setAttribute('playsinline', '');
        video.setAttribute('muted', '');
        video.muted = true;
        container.appendChild(video);
        player.appendChild(container);
        return video;
      };
    })();
    """#

    /// The page: it forbids building HTML from text, as YouTube's does, sets its first data in
    /// two scripts, and then reads the rest the ways the real site was seen to.
    private static let page = #"""
    <!doctype html>
    <html lang="en"><head><meta charset="utf-8">
    <meta http-equiv="Content-Security-Policy" content="require-trusted-types-for 'script'">
    <title>Stand-in for the mobile site</title>
    <script>
    var ytInitialPlayerResponse = window.__site.player;
    var ytInitialData = window.__site.initialText;
    </script>
    </head><body>
    <ytm-mobile-topbar-renderer><ytm-button-renderer id="open-app"><a href="vnd.youtube://m.youtube.com/">Open App</a></ytm-button-renderer></ytm-mobile-topbar-renderer>
    <div id="player-container-id" style="position:relative;width:320px;height:180px">
      <div id="movie_player"></div>
      <div id="player-control-container"><div class="player-controls-top"><button class="icon-button">gear</button></div></div>
    </div>
    <script>window.__buildPlayer(document.getElementById('movie_player'));</script>
    <ytm-item-section-renderer><lazy-list>
      <ytm-video-with-context-renderer id="plain"><a href="/watch?v=found1">A video</a></ytm-video-with-context-renderer>
      <ytm-video-with-context-renderer id="short"><a href="/shorts/abcdefghijk">A Short</a></ytm-video-with-context-renderer>
      <grid-shelf-view-model id="shelf"><ytm-shorts-lockup-view-model>s</ytm-shorts-lockup-view-model></grid-shelf-view-model>
      <ad-slot-renderer id="ad">ad</ad-slot-renderer>
    </lazy-list></ytm-item-section-renderer>
    <script>
    (async function () {
      var seen = window.__seen = {};
      try {
        seen.initialPlayer = window.ytInitialPlayerResponse;
        seen.initialData = JSON.parse(window.ytInitialData);
        var post = { method: 'POST', body: '{}' };
        var player = await fetch('/youtubei/v1/player?prettyPrint=false', post);
        seen.player = JSON.parse(await player.text());
        var watch = await fetch('/youtubei/v1/get_watch?prettyPrint=false', post);
        var reader = watch.body.getReader();
        var decoder = new TextDecoder();
        var text = '';
        for (;;) {
          var step = await reader.read();
          if (step.done) break;
          text += decoder.decode(step.value, { stream: true });
        }
        seen.watchText = text + decoder.decode();
        var search = await fetch(new Request('/youtubei/v1/search?prettyPrint=false', post));
        seen.searchStatus = search.status;
        seen.searchType = search.headers.get('content-type');
        seen.search = await search.json();
        seen.other = await (await fetch('/other.json')).text();
        seen.missingStatus = (await fetch('/youtubei/v1/browse?prettyPrint=false', post)).status;

        seen.hidden = document.hidden;
        seen.visibility = document.visibilityState;
        seen.heard = 0;
        document.addEventListener('visibilitychange', function () { seen.heard++; });
        document.dispatchEvent(new Event('visibilitychange'));

        var display = function (id) { return getComputedStyle(document.getElementById(id)).display; };
        seen.styleSheet = !!document.getElementById('longform-style');
        seen.adDisplay = display('ad');
        seen.shortDisplay = display('short');
        seen.shelfDisplay = display('shelf');
        seen.openAppDisplay = display('open-app');
        seen.videoDisplay = display('plain');

        var detail = {
          href: '/shorts/abcdefghijk',
          ve: 37414,
          endpoint: { reelWatchEndpoint: { videoId: 'abcdefghijk' } }
        };
        window.dispatchEvent(new CustomEvent('navigate', { detail: detail }));
        seen.navigateTo = detail.href;
        seen.navigateVe = detail.ve;
        seen.navigateVideo = detail.endpoint && detail.endpoint.watchEndpoint ? detail.endpoint.watchEndpoint.videoId : null;

        var link = document.createElement('a');
        link.setAttribute('href', '/shorts/abcdefghijk?t=9');
        link.addEventListener('click', function (event) { event.preventDefault(); });
        document.body.appendChild(link);
        link.click();
        seen.linkTo = link.getAttribute('href');
      } catch (error) {
        seen.error = String((error && error.stack) || error);
      }
      window.webkit.messageHandlers.test.postMessage('done');
    })();
    </script>
    </body></html>
    """#
}
