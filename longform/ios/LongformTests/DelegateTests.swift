import XCTest
@testable import Longform

/// WebKit calls its delegates by name and does not complain when a name is missing: a method
/// whose signature drifted from the SDK's is simply never called. This asks for each by name.
final class DelegateTests: XCTestCase {
    @MainActor
    func testWebKitFindsTheMethodsItCalls() {
        let browser = BrowserViewController()
        for name in [
            "webView:decidePolicyForNavigationAction:decisionHandler:",
            "webView:didStartProvisionalNavigation:",
            "webView:didFinishNavigation:",
            "webView:didFailNavigation:withError:",
            "webView:didFailProvisionalNavigation:withError:",
            "webViewWebContentProcessDidTerminate:",
            "webView:createWebViewWithConfiguration:forNavigationAction:windowFeatures:",
            "webView:runJavaScriptAlertPanelWithMessage:initiatedByFrame:completionHandler:",
            "webView:runJavaScriptConfirmPanelWithMessage:initiatedByFrame:completionHandler:",
            "webView:runJavaScriptTextInputPanelWithPrompt:defaultText:initiatedByFrame:completionHandler:",
            "userContentController:didReceiveScriptMessage:",
            "gestureRecognizer:shouldRecognizeSimultaneouslyWithGestureRecognizer:",
        ] {
            XCTAssertTrue(browser.responds(to: NSSelectorFromString(name)), name)
        }
    }

    @MainActor
    func testTheSceneHearsAboutTheAppComingAndGoing() {
        let scene = SceneDelegate()
        for name in [
            "scene:willConnectToSession:options:",
            "scene:openURLContexts:",
            "windowScene:performActionForShortcutItem:completionHandler:",
            "sceneWillResignActive:",
            "sceneDidEnterBackground:",
            "sceneWillEnterForeground:",
            "sceneDidBecomeActive:",
        ] {
            XCTAssertTrue(scene.responds(to: NSSelectorFromString(name)), name)
        }
    }
}
