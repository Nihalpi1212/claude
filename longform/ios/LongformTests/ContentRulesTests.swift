import WebKit
import XCTest
@testable import Longform

final class ContentRulesTests: XCTestCase {
    private final class Outcome {
        var compiled = false
        var failure: String?
    }

    /// WebKit's rule compiler is strict about the patterns it accepts, and says so only here.
    @MainActor
    func testWebKitCompilesTheRules() throws {
        let source = try XCTUnwrap(ContentRules.source(), "the blocking rules are missing from the app")
        let found: WKContentRuleListStore? = WKContentRuleListStore.default()
        let store = try XCTUnwrap(found)
        let identifier = "longform-test-" + UUID().uuidString
        let outcome = Outcome()
        let done = expectation(description: "the rules are compiled")
        store.compileContentRuleList(forIdentifier: identifier, encodedContentRuleList: source) { list, error in
            outcome.compiled = list != nil
            if let error { outcome.failure = String(describing: error) }
            done.fulfill()
        }
        wait(for: [done], timeout: 120)
        XCTAssertNil(outcome.failure)
        XCTAssertTrue(outcome.compiled)

        let removed = expectation(description: "the test's copy is removed")
        store.removeContentRuleList(forIdentifier: identifier) { _ in removed.fulfill() }
        wait(for: [removed], timeout: 30)
    }

    @MainActor
    func testTheNameOfTheCompiledRulesFollowsTheirText() {
        let first = ContentRules.identifier(for: "[]")
        XCTAssertTrue(first.hasPrefix("longform-"))
        XCTAssertEqual(first.count, "longform-".count + 16)
        XCTAssertEqual(first, ContentRules.identifier(for: "[]"))
        XCTAssertNotEqual(first, ContentRules.identifier(for: "[ ]"))
    }
}
