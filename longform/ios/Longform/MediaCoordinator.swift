import UIKit
import WebKit

/// Carries the app's life-cycle to the page and keeps the app alive long enough in the
/// background for the page to carry on playing.
///
/// WebKit pauses a video with a picture when the app leaves the foreground, unless the video is
/// in picture in picture. The engine, told here that the app went to the background, starts it
/// again; from then on the `audio` background mode keeps the app running. Commands reach the
/// page through `evaluateJavaScript`, which WebKit runs as if the user had tapped, so the page
/// may start playback or picture in picture in response.
@MainActor
final class MediaCoordinator {
    /// What the engine last reported about the page's video.
    struct State: Equatable {
        var hasVideo = false
        var playing = false
        var pictureInPicture = false
    }

    weak var webView: WKWebView?
    var settings = AppSettings.load()
    private(set) var state = State()
    private var isInBackground = false
    private var backgroundTask: UIBackgroundTaskIdentifier = .invalid
    private var resumeTask: Task<Void, Never>?

    // MARK: Page to app

    func update(from message: [String: Any]) {
        state = State(
            hasVideo: message["hasVideo"] as? Bool ?? false,
            playing: message["playing"] as? Bool ?? false,
            pictureInPicture: message["pip"] as? Bool ?? false
        )
    }

    // MARK: App to page

    func send(_ command: String, _ payload: [String: Any] = [:]) {
        guard let webView else { return }
        var detail = payload
        detail["cmd"] = command
        guard JSONSerialization.isValidJSONObject(detail),
              let data = try? JSONSerialization.data(withJSONObject: detail),
              let json = String(data: data, encoding: .utf8) else { return }
        let script = "window.dispatchEvent(new CustomEvent('longform-command',{detail:\(json)}));"
        webView.evaluateJavaScript(script, completionHandler: nil)
    }

    func sceneWillResignActive() {
        // Sent while the app is still in front: the last moment picture in picture can start,
        // and the moment from which a pause can be iOS's own and not the person's.
        send("willResignActive")
    }

    func sceneDidEnterBackground() {
        isInBackground = true
        send("didEnterBackground")
        guard settings.backgroundPlay else { return }
        beginBackgroundTask()
        // WebKit's own pause can land after the first message, and a start can be refused. So
        // the app asks a few more times, whatever the page said in between: the engine does
        // nothing while the video plays, when the pause was the person's, or when the pause
        // came later than WebKit's own does.
        resumeTask?.cancel()
        resumeTask = Task { @MainActor [weak self] in
            for pause in [0.35, 0.55, 0.9, 1.7] {
                try? await Task.sleep(nanoseconds: UInt64(pause * 1_000_000_000))
                guard let self, !Task.isCancelled, self.isInBackground else { return }
                self.send("resumeIfInterrupted")
            }
            // From here on, audio that plays keeps the app alive by itself, and a page that did
            // not start again has nothing to keep alive.
            try? await Task.sleep(nanoseconds: 2_500_000_000)
            guard !Task.isCancelled else { return }
            self?.endBackgroundTask()
        }
    }

    func sceneWillEnterForeground() {
        isInBackground = false
        resumeTask?.cancel()
        endBackgroundTask()
        send("willEnterForeground")
    }

    func sceneDidBecomeActive() {
        isInBackground = false
        send("didBecomeActive")
    }

    // MARK: Staying alive

    private func beginBackgroundTask() {
        guard backgroundTask == .invalid else { return }
        backgroundTask = UIApplication.shared.beginBackgroundTask(withName: "Longform resume playback") { [weak self] in
            self?.endBackgroundTask()
        }
    }

    private func endBackgroundTask() {
        guard backgroundTask != .invalid else { return }
        UIApplication.shared.endBackgroundTask(backgroundTask)
        backgroundTask = .invalid
    }
}
