import SwiftUI
import UIKit
import WebKit

/// What the engine last said about itself. Shown under Diagnostics.
struct EngineReport {
    var version = ""
    var page = ""
    var startedAt: Date?
    var counters: [String: Int] = [:]
    var notes: [String] = []
}

/// The whole app: one web view on YouTube's mobile site, with the engine injected into it.
final class BrowserViewController: UIViewController {
    static let messageName = "longform"

    let media = MediaCoordinator()

    private(set) var webView: WKWebView?
    /// The web view's place on the screen. For fullscreen WebKit takes a web view out of the
    /// view it is in and later puts it back by its frame; layout constraints on the web view
    /// itself do not survive that. So this view has the constraints, and the web view fills it.
    private let pagePlace = UIView()
    private var settings = AppSettings.load()
    private var engine: EngineSource?
    private var ruleList: WKContentRuleList?
    private var pendingURL: URL?
    private var observations: [NSKeyValueObservation] = []
    private let progressView = UIProgressView(progressViewStyle: .bar)
    private let refreshControl = UIRefreshControl()
    private var errorOverlay: ErrorOverlayView?
    private(set) var report = EngineReport()
    private var pageIsDark = false

    /// `.allow` lets iOS hand a tapped youtube.com or youtu.be link to the YouTube app when it
    /// is installed. WebKit's "allow without trying app links" policy is the value two above
    /// `.allow` (`_WKNavigationActionPolicyAllowWithoutTryingAppLink`); other WebKit browsers on
    /// iOS use it for the same reason.
    private static let allowInPlace =
        WKNavigationActionPolicy(rawValue: WKNavigationActionPolicy.allow.rawValue + 2) ?? .allow

    /// Appended to the system's user agent, so that the whole string is the one Safari sends.
    /// Without the Version and Safari tokens, Google's sign-in refuses the web view.
    private static var safariApplicationName: String {
        let version = ProcessInfo.processInfo.operatingSystemVersion
        return "Version/\(version.majorVersion).\(version.minorVersion) Mobile/15E148 Safari/604.1"
    }

    /// True when the app was started only to host its unit tests, which bring their own pages.
    static let isHostingTests = ProcessInfo.processInfo.environment["XCTestConfigurationFilePath"] != nil

    override var preferredStatusBarStyle: UIStatusBarStyle {
        pageIsDark ? .lightContent : .darkContent
    }

    // MARK: Life cycle

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = UIColor(named: "LaunchBackground") ?? .systemBackground
        engine = EngineStore.active()
        ContentRules.load { [weak self] list in
            guard let self else { return }
            self.ruleList = list
            self.buildWebView()
            guard !Self.isHostingTests else { return }
            self.load(self.pendingURL ?? Router.home)
            self.pendingURL = nil
            self.lookForNewerRulesIfDue()
        }
    }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        showSettingsTipOnce()
    }

    /// The settings have no button on the page, which is YouTube's. Said once, at first launch.
    private func showSettingsTipOnce() {
        let defaults = UserDefaults.standard
        guard !Self.isHostingTests, !defaults.bool(forKey: AppSettings.Key.tipShown),
              presentedViewController == nil else { return }
        defaults.set(true, forKey: AppSettings.Key.tipShown)
        let alert = UIAlertController(
            title: "Where the settings are",
            message: "Hold two fingers on the page to open Longform's settings. "
                + "They are also in the menu of the app's icon on the Home Screen.",
            preferredStyle: .alert)
        alert.addAction(UIAlertAction(title: "OK", style: .default))
        present(alert, animated: true)
    }

    /// Opens a link handed to the app (the `longform:` scheme, or a YouTube link).
    func open(deepLink url: URL) {
        guard let target = Router.resolveDeepLink(url) else { return }
        if webView == nil {
            pendingURL = target
        } else {
            load(target)
        }
    }

    private func load(_ url: URL) {
        hideError()
        webView?.load(URLRequest(url: url))
    }

    // MARK: Building the web view

    private func buildWebView() {
        let configuration = WKWebViewConfiguration()
        configuration.websiteDataStore = .default()
        configuration.allowsInlineMediaPlayback = true
        configuration.allowsPictureInPictureMediaPlayback = true
        configuration.allowsAirPlayForMediaPlayback = true
        configuration.mediaTypesRequiringUserActionForPlayback = []
        configuration.defaultWebpagePreferences.preferredContentMode = .mobile
        configuration.preferences.isElementFullscreenEnabled = true
        configuration.applicationNameForUserAgent = Self.safariApplicationName
        installUserContent(into: configuration.userContentController)

        let webView = WKWebView(frame: .zero, configuration: configuration)
        webView.navigationDelegate = self
        webView.uiDelegate = self
        webView.allowsBackForwardNavigationGestures = true
        webView.allowsLinkPreview = false
        webView.isOpaque = false
        webView.backgroundColor = .clear
        webView.scrollView.backgroundColor = .clear
        webView.scrollView.contentInsetAdjustmentBehavior = .never
        if #available(iOS 16.4, *) {
            // A personal app: its owner may look inside with Safari's Web Inspector.
            webView.isInspectable = true
        }
        pagePlace.translatesAutoresizingMaskIntoConstraints = false
        pagePlace.backgroundColor = .clear
        view.addSubview(pagePlace)
        webView.frame = pagePlace.bounds
        webView.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        pagePlace.addSubview(webView)

        progressView.translatesAutoresizingMaskIntoConstraints = false
        progressView.trackTintColor = .clear
        progressView.progressTintColor = UIColor(red: 0.27, green: 0.80, blue: 0.86, alpha: 1)
        progressView.isHidden = true
        view.addSubview(progressView)

        let guide = view.safeAreaLayoutGuide
        NSLayoutConstraint.activate([
            pagePlace.topAnchor.constraint(equalTo: guide.topAnchor),
            pagePlace.leadingAnchor.constraint(equalTo: guide.leadingAnchor),
            pagePlace.trailingAnchor.constraint(equalTo: guide.trailingAnchor),
            pagePlace.bottomAnchor.constraint(equalTo: guide.bottomAnchor),
            progressView.topAnchor.constraint(equalTo: guide.topAnchor),
            progressView.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            progressView.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            progressView.heightAnchor.constraint(equalToConstant: 2),
        ])

        refreshControl.addTarget(self, action: #selector(refreshPulled), for: .valueChanged)
        webView.scrollView.refreshControl = refreshControl

        let press = UILongPressGestureRecognizer(target: self, action: #selector(settingsGesture(_:)))
        press.numberOfTouchesRequired = 2
        press.minimumPressDuration = 0.7
        press.delegate = self
        // On the screen, not on the web view: the "did not load" screen lies over the web view.
        view.addGestureRecognizer(press)

        observations = [
            webView.observe(\.estimatedProgress, options: [.new]) { [weak self] webView, _ in
                let progress = webView.estimatedProgress
                DispatchQueue.main.async { self?.showProgress(progress) }
            },
            webView.observe(\.underPageBackgroundColor, options: [.initial, .new]) { [weak self] webView, _ in
                let color = webView.underPageBackgroundColor
                DispatchQueue.main.async { self?.applyPageColor(color) }
            },
            webView.observe(\.url, options: [.new]) { [weak self] webView, _ in
                let url = webView.url
                DispatchQueue.main.async { self?.urlChanged(to: url) }
            },
            webView.observe(\.fullscreenState, options: [.new]) { [weak self] webView, _ in
                let isOver = webView.fullscreenState == .notInFullscreen
                DispatchQueue.main.async { if isOver { self?.fillPagePlace() } }
            },
        ]

        self.webView = webView
        media.webView = webView
        media.settings = settings
    }

    /// The script, the message channel and the blocking rules. Called again whenever the
    /// settings or the script change; a page picks them up when it next loads.
    private func installUserContent(into controller: WKUserContentController) {
        controller.removeAllUserScripts()
        controller.removeAllContentRuleLists()
        controller.removeScriptMessageHandler(forName: Self.messageName)
        controller.add(WeakMessageHandler(self), name: Self.messageName)
        if let engine {
            let source = EngineStore.script(from: engine, settings: settings)
            controller.addUserScript(WKUserScript(source: source, injectionTime: .atDocumentStart, forMainFrameOnly: true))
        }
        if settings.blockAds, let ruleList {
            controller.add(ruleList)
        }
    }

    // MARK: Appearance

    private func showProgress(_ progress: Double) {
        let loading = progress < 1
        progressView.isHidden = !loading
        progressView.setProgress(Float(progress), animated: loading && progress > Double(progressView.progress))
    }

    private func applyPageColor(_ color: UIColor?) {
        let color = (color ?? .systemBackground).resolvedColor(with: traitCollection)
        view.backgroundColor = color
        var red: CGFloat = 0, green: CGFloat = 0, blue: CGFloat = 0, alpha: CGFloat = 0
        if color.getRed(&red, green: &green, blue: &blue, alpha: &alpha) {
            pageIsDark = (0.299 * red + 0.587 * green + 0.114 * blue) < 0.5
        }
        setNeedsStatusBarAppearanceUpdate()
    }

    /// After fullscreen the web view is back in its place with the frame WebKit gave it. Should
    /// that frame ever be off, the web view is given the whole of its place again.
    private func fillPagePlace() {
        guard let webView, webView.superview === pagePlace else { return }
        webView.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        webView.frame = pagePlace.bounds
    }

    private func urlChanged(to url: URL?) {
        guard let webView, let url else { return }
        // Pulling down on a watch page would reload it and stop the video.
        let wantsRefresh = url.path != "/watch"
        if wantsRefresh != (webView.scrollView.refreshControl != nil) {
            webView.scrollView.refreshControl = wantsRefresh ? refreshControl : nil
        }
        leaveShortsIfReached()
    }

    /// Second line of defence: the engine turns Shorts links into watch links before the page
    /// navigates. If a Shorts address is reached anyway, the video takes its place among the
    /// pages gone through, so that going back does not lead onto the Short again.
    private func leaveShortsIfReached() {
        guard settings.hideShorts, let webView, !webView.isLoading, let url = webView.url,
              Router.isYouTube(url.host ?? ""), let target = Router.watchURL(forShortsURL: url),
              let data = try? JSONSerialization.data(withJSONObject: [target.absoluteString]),
              let list = String(data: data, encoding: .utf8) else { return }
        webView.evaluateJavaScript("location.replace(\(list)[0]); 1") { [weak self] _, error in
            guard error != nil else { return }
            // A page that cannot run a script is left the plain way.
            DispatchQueue.main.async { self?.webView?.load(URLRequest(url: target)) }
        }
    }

    @objc private func refreshPulled() {
        webView?.reload()
        DispatchQueue.main.asyncAfter(deadline: .now() + 1.2) { [weak self] in
            self?.refreshControl.endRefreshing()
        }
    }

    // MARK: Settings

    @objc private func settingsGesture(_ recognizer: UILongPressGestureRecognizer) {
        if recognizer.state == .began { presentSettings() }
    }

    func presentSettings() {
        guard isViewLoaded, view.window != nil, presentedViewController == nil else { return }
        let model = SettingsModel(engine: EngineStore.active(), diagnostics: diagnosticRows())
        model.onReload = { [weak self] in self?.webView?.reload() }
        model.onGoHome = { [weak self] in self?.load(Router.home) }
        model.onEraseData = { [weak self] in self?.eraseSiteData() }
        model.onClose = { [weak self] in self?.applySettings() }
        let host = UIHostingController(rootView: SettingsView(model: model))
        host.modalPresentationStyle = .pageSheet
        if let sheet = host.sheetPresentationController {
            sheet.detents = [.large()]
            sheet.prefersGrabberVisible = true
        }
        present(host, animated: true)
    }

    private func applySettings() {
        let latest = AppSettings.load()
        let latestEngine = EngineStore.active()
        let engineChanged = latestEngine?.version != engine?.version || latestEngine?.origin != engine?.origin
        let pageChanged = engineChanged
            || latest.blockAds != settings.blockAds
            || latest.hideShorts != settings.hideShorts
            || latest.backgroundPlay != settings.backgroundPlay
            || latest.pipButton != settings.pipButton
            || latest.autoPip != settings.autoPip
            || latest.debug != settings.debug
        settings = latest
        engine = latestEngine
        media.settings = latest
        guard pageChanged, let webView else { return }
        installUserContent(into: webView.configuration.userContentController)
        webView.reload()
    }

    private func eraseSiteData() {
        WKWebsiteDataStore.default().removeData(
            ofTypes: WKWebsiteDataStore.allWebsiteDataTypes(),
            modifiedSince: .distantPast
        ) { [weak self] in
            DispatchQueue.main.async { self?.load(Router.home) }
        }
    }

    private func lookForNewerRulesIfDue() {
        guard settings.autoUpdateRules else { return }
        let defaults = UserDefaults.standard
        let now = Date().timeIntervalSince1970
        guard now - defaults.double(forKey: AppSettings.Key.lastRulesCheck) > 24 * 3600 else { return }
        defaults.set(now, forKey: AppSettings.Key.lastRulesCheck)
        EngineStore.update(from: settings.rulesURL) { [weak self] result in
            guard let self, case .success(.updated) = result else { return }
            // In use from the next page load; a video that is playing is not interrupted.
            self.engine = EngineStore.active()
            if let webView = self.webView {
                self.installUserContent(into: webView.configuration.userContentController)
            }
        }
    }

    private func diagnosticRows() -> [DiagnosticRow] {
        var rows: [DiagnosticRow] = []
        if let startedAt = report.startedAt {
            let formatter = RelativeDateTimeFormatter()
            rows.append(DiagnosticRow(name: "Engine started", value: formatter.localizedString(for: startedAt, relativeTo: Date())))
            rows.append(DiagnosticRow(name: "On page", value: report.page))
            rows.append(DiagnosticRow(name: "Engine version", value: report.version))
        } else {
            rows.append(DiagnosticRow(name: "Engine started", value: "not yet"))
        }
        for key in report.counters.keys.sorted() {
            rows.append(DiagnosticRow(name: key, value: String(report.counters[key] ?? 0)))
        }
        for note in report.notes.suffix(5) {
            rows.append(DiagnosticRow(name: "Note", value: note))
        }
        rows.append(DiagnosticRow(name: "Blocking rules", value: ruleList == nil ? "not compiled" : (settings.blockAds ? "on" : "off")))
        return rows
    }

    // MARK: Errors

    private func showError(_ message: String) {
        hideError()
        let overlay = ErrorOverlayView(message: message)
        overlay.onRetry = { [weak self] in
            guard let self else { return }
            self.hideError()
            if let webView = self.webView, webView.url != nil {
                webView.reload()
            } else {
                self.load(Router.home)
            }
        }
        overlay.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(overlay)
        NSLayoutConstraint.activate([
            overlay.topAnchor.constraint(equalTo: view.topAnchor),
            overlay.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            overlay.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            overlay.bottomAnchor.constraint(equalTo: view.bottomAnchor),
        ])
        errorOverlay = overlay
    }

    private func hideError() {
        errorOverlay?.removeFromSuperview()
        errorOverlay = nil
    }

    /// True while the "did not load" screen covers the page.
    var isShowingError: Bool { errorOverlay != nil }

    private func handleLoadFailure(_ error: Error) {
        refreshControl.endRefreshing()
        let failure = error as NSError
        // Cancelled, or interrupted by this app's own routing: not failures.
        if failure.domain == NSURLErrorDomain, failure.code == NSURLErrorCancelled { return }
        if failure.domain == "WebKitErrorDomain", [102, 204].contains(failure.code) { return }
        showError(failure.localizedDescription)
    }

    private func openExternally(_ url: URL) {
        UIApplication.shared.open(url, options: [:], completionHandler: nil)
        // YouTube shows a "leaving YouTube" page before an outside link. Do not strand the
        // user on it.
        if let webView, webView.url?.path == "/redirect", webView.canGoBack {
            webView.goBack()
        }
    }

    private func route(_ url: URL, isMainFrame: Bool, isBackForward: Bool = false) -> Route {
        Router.decide(url: url, isMainFrame: isMainFrame, hideShorts: settings.hideShorts, isBackForward: isBackForward)
    }
}

// MARK: - Messages from the engine

extension BrowserViewController: WKScriptMessageHandler {
    func userContentController(_ userContentController: WKUserContentController, didReceive message: WKScriptMessage) {
        // Any script in the page can post here, so a message only ever reports state; it is
        // never an instruction to do something that matters.
        guard message.name == Self.messageName,
              message.frameInfo.isMainFrame,
              Router.isYouTube(message.frameInfo.securityOrigin.host),
              let body = message.body as? [String: Any],
              let type = body["type"] as? String else { return }
        switch type {
        case "ready":
            report = EngineReport(
                version: String((body["version"] as? String ?? "").prefix(24)),
                page: String((body["page"] as? String ?? "").prefix(80)),
                startedAt: Date()
            )
        case "media":
            media.update(from: body)
        case "stats":
            if let counters = body["counters"] as? [String: Any] {
                var numbers: [String: Int] = [:]
                for (key, value) in counters.prefix(24) {
                    if let number = value as? NSNumber { numbers[String(key.prefix(40))] = number.intValue }
                }
                report.counters = numbers
            }
            if let notes = body["notes"] as? [String] {
                report.notes = notes.suffix(8).map { String($0.prefix(160)) }
            }
        case "settings":
            presentSettings()
        default:
            break
        }
    }
}

/// The content controller keeps its handlers alive; this keeps it from keeping the view
/// controller alive too.
private final class WeakMessageHandler: NSObject, WKScriptMessageHandler {
    private weak var target: WKScriptMessageHandler?

    init(_ target: WKScriptMessageHandler) {
        self.target = target
    }

    func userContentController(_ userContentController: WKUserContentController, didReceive message: WKScriptMessage) {
        target?.userContentController(userContentController, didReceive: message)
    }
}

// MARK: - Navigation

extension BrowserViewController: WKNavigationDelegate {
    // The delegate methods that answer WebKit are written in their `async` form. The forms that
    // take a completion handler changed their closure types between SDKs, and a method that no
    // longer matches is not an error: it is silently never called.
    func webView(
        _ webView: WKWebView,
        decidePolicyFor navigationAction: WKNavigationAction
    ) async -> WKNavigationActionPolicy {
        guard let url = navigationAction.request.url else { return .cancel }
        // No target frame means the page asked for a new window; `createWebViewWith` decides.
        let isMainFrame = navigationAction.targetFrame?.isMainFrame ?? true
        let isBackForward = navigationAction.navigationType == .backForward
        switch route(url, isMainFrame: isMainFrame, isBackForward: isBackForward) {
        case .allow:
            return Self.allowInPlace
        case .rewrite(let target):
            DispatchQueue.main.async { webView.load(URLRequest(url: target)) }
            return .cancel
        case .external:
            openExternally(url)
            return .cancel
        case .block:
            return .cancel
        }
    }

    func webView(_ webView: WKWebView, didStartProvisionalNavigation navigation: WKNavigation!) {
        hideError()
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        refreshControl.endRefreshing()
        leaveShortsIfReached()
    }

    func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
        handleLoadFailure(error)
    }

    func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
        handleLoadFailure(error)
    }

    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        // iOS reclaimed the page's process (memory pressure). Bring the page back.
        webView.reload()
    }
}

// MARK: - Windows, dialogs, permissions

extension BrowserViewController: WKUIDelegate {
    func webView(
        _ webView: WKWebView,
        createWebViewWith configuration: WKWebViewConfiguration,
        for navigationAction: WKNavigationAction,
        windowFeatures: WKWindowFeatures
    ) -> WKWebView? {
        // There is one window. A link that asks for a new one opens here or in Safari.
        guard let url = navigationAction.request.url else { return nil }
        switch route(url, isMainFrame: true) {
        case .allow:
            // A window asked for without an address (about:blank, to be filled in later) has
            // nothing to show, and loading it here would wipe the one page there is.
            if ["http", "https"].contains(url.scheme?.lowercased() ?? "") {
                webView.load(navigationAction.request)
            }
        case .rewrite(let target):
            webView.load(URLRequest(url: target))
        case .external:
            openExternally(url)
        case .block:
            break
        }
        return nil
    }

    func webView(
        _ webView: WKWebView,
        runJavaScriptAlertPanelWithMessage message: String,
        initiatedByFrame frame: WKFrameInfo
    ) async {
        guard canPresentDialog else { return }
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            let alert = UIAlertController(title: nil, message: message, preferredStyle: .alert)
            alert.addAction(UIAlertAction(title: "OK", style: .default) { _ in continuation.resume() })
            present(alert, animated: true)
        }
    }

    func webView(
        _ webView: WKWebView,
        runJavaScriptConfirmPanelWithMessage message: String,
        initiatedByFrame frame: WKFrameInfo
    ) async -> Bool {
        guard canPresentDialog else { return false }
        return await withCheckedContinuation { (continuation: CheckedContinuation<Bool, Never>) in
            let alert = UIAlertController(title: nil, message: message, preferredStyle: .alert)
            alert.addAction(UIAlertAction(title: "Cancel", style: .cancel) { _ in continuation.resume(returning: false) })
            alert.addAction(UIAlertAction(title: "OK", style: .default) { _ in continuation.resume(returning: true) })
            present(alert, animated: true)
        }
    }

    func webView(
        _ webView: WKWebView,
        runJavaScriptTextInputPanelWithPrompt prompt: String,
        defaultText: String?,
        initiatedByFrame frame: WKFrameInfo
    ) async -> String? {
        guard canPresentDialog else { return nil }
        return await withCheckedContinuation { (continuation: CheckedContinuation<String?, Never>) in
            let alert = UIAlertController(title: nil, message: prompt, preferredStyle: .alert)
            alert.addTextField { $0.text = defaultText }
            alert.addAction(UIAlertAction(title: "Cancel", style: .cancel) { _ in continuation.resume(returning: nil) })
            alert.addAction(UIAlertAction(title: "OK", style: .default) { [weak alert] _ in
                continuation.resume(returning: alert?.textFields?.first?.text ?? "")
            })
            present(alert, animated: true)
        }
    }

    /// A dialog that cannot be shown must not be waited for: the page would hang on it.
    private var canPresentDialog: Bool {
        isViewLoaded && view.window != nil && presentedViewController == nil
    }
}

// MARK: - Gestures

extension BrowserViewController: UIGestureRecognizerDelegate {
    func gestureRecognizer(
        _ gestureRecognizer: UIGestureRecognizer,
        shouldRecognizeSimultaneouslyWith otherGestureRecognizer: UIGestureRecognizer
    ) -> Bool {
        true
    }
}

// MARK: - Error screen

private final class ErrorOverlayView: UIView {
    var onRetry: (() -> Void)?

    init(message: String) {
        super.init(frame: .zero)
        backgroundColor = .systemBackground

        let title = UILabel()
        title.text = "The page did not load"
        title.font = .preferredFont(forTextStyle: .headline)
        title.textAlignment = .center

        let detail = UILabel()
        detail.text = message
        detail.font = .preferredFont(forTextStyle: .subheadline)
        detail.textColor = .secondaryLabel
        detail.textAlignment = .center
        detail.numberOfLines = 0

        var configuration = UIButton.Configuration.filled()
        configuration.title = "Try again"
        let button = UIButton(configuration: configuration, primaryAction: UIAction { [weak self] _ in
            self?.onRetry?()
        })

        let stack = UIStackView(arrangedSubviews: [title, detail, button])
        stack.axis = .vertical
        stack.alignment = .center
        stack.spacing = 12
        stack.setCustomSpacing(20, after: detail)
        stack.translatesAutoresizingMaskIntoConstraints = false
        addSubview(stack)
        NSLayoutConstraint.activate([
            stack.centerYAnchor.constraint(equalTo: centerYAnchor),
            stack.leadingAnchor.constraint(equalTo: layoutMarginsGuide.leadingAnchor, constant: 16),
            stack.trailingAnchor.constraint(equalTo: layoutMarginsGuide.trailingAnchor, constant: -16),
        ])
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not used")
    }
}
