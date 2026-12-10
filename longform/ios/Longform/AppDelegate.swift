import AVFoundation
import UIKit

@main
final class AppDelegate: UIResponder, UIApplicationDelegate {
    func application(
        _ application: UIApplication,
        didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?
    ) -> Bool {
        AppSettings.registerDefaults()
        declarePlaybackAudio()
        return true
    }

    func application(
        _ application: UIApplication,
        configurationForConnecting connectingSceneSession: UISceneSession,
        options: UIScene.ConnectionOptions
    ) -> UISceneConfiguration {
        let configuration = UISceneConfiguration(name: "Default", sessionRole: connectingSceneSession.role)
        configuration.delegateClass = SceneDelegate.self
        return configuration
    }

    /// Declares that this app plays audio the user asked for, so the silent switch does not mute
    /// it and the `audio` background mode applies. The session is deliberately not activated
    /// here: activating at launch would stop music playing in another app before the user has
    /// started a video.
    private func declarePlaybackAudio() {
        do {
            try AVAudioSession.sharedInstance().setCategory(.playback, mode: .moviePlayback)
        } catch {
            NSLog("Longform: could not set the audio session category: \(error.localizedDescription)")
        }
    }
}
