import UIKit

final class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    static let settingsShortcutType = "com.longform.personal.settings"

    var window: UIWindow?

    private var browser: BrowserViewController? {
        window?.rootViewController as? BrowserViewController
    }

    func scene(
        _ scene: UIScene,
        willConnectTo session: UISceneSession,
        options connectionOptions: UIScene.ConnectionOptions
    ) {
        guard let windowScene = scene as? UIWindowScene else { return }
        let browser = BrowserViewController()
        let window = UIWindow(windowScene: windowScene)
        window.rootViewController = browser
        window.makeKeyAndVisible()
        self.window = window

        if let url = connectionOptions.urlContexts.first?.url {
            browser.open(deepLink: url)
        }
        if let item = connectionOptions.shortcutItem {
            // The view is not on screen yet; present once it is.
            DispatchQueue.main.async { [weak self] in _ = self?.handleShortcut(item) }
        }
    }

    func scene(_ scene: UIScene, openURLContexts URLContexts: Set<UIOpenURLContext>) {
        guard let url = URLContexts.first?.url else { return }
        browser?.open(deepLink: url)
    }

    func windowScene(
        _ windowScene: UIWindowScene,
        performActionFor shortcutItem: UIApplicationShortcutItem,
        completionHandler: @escaping (Bool) -> Void
    ) {
        completionHandler(handleShortcut(shortcutItem))
    }

    private func handleShortcut(_ item: UIApplicationShortcutItem) -> Bool {
        guard item.type == Self.settingsShortcutType, let browser else { return false }
        browser.presentSettings()
        return true
    }

    // The page has to hear about these: the engine uses them to keep audio going in the
    // background and to start or leave picture in picture.

    func sceneWillResignActive(_ scene: UIScene) {
        browser?.media.sceneWillResignActive()
    }

    func sceneDidEnterBackground(_ scene: UIScene) {
        browser?.media.sceneDidEnterBackground()
    }

    func sceneWillEnterForeground(_ scene: UIScene) {
        browser?.media.sceneWillEnterForeground()
    }

    func sceneDidBecomeActive(_ scene: UIScene) {
        browser?.media.sceneDidBecomeActive()
    }
}
