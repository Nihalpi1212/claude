import XCTest
@testable import Longform

final class EngineStoreTests: XCTestCase {
    private let settings = AppSettings(
        blockAds: false,
        hideShorts: true,
        backgroundPlay: true,
        pipButton: true,
        autoPip: false,
        autoUpdateRules: false,
        rulesURL: AppSettings.defaultRulesURL,
        debug: true
    )

    func testTheScriptInTheAppIsAccepted() throws {
        let engine = try XCTUnwrap(EngineStore.bundled(), "the filter script is missing from the app")
        XCTAssertEqual(engine.origin, .bundled)
        XCTAssertTrue(EngineStore.isVersion(engine.version), engine.version)
        XCTAssertEqual(
            engine.text.components(separatedBy: EngineStore.configMarker).count, 2,
            "the place for the settings must be in the script exactly once")
    }

    func testTheSettingsAreWrittenIntoTheScript() throws {
        let engine = try XCTUnwrap(EngineStore.bundled())
        let script = EngineStore.script(from: engine, settings: settings)
        XCTAssertFalse(script.contains(EngineStore.configMarker))
        XCTAssertTrue(
            script.contains(
                #"{"autoPip":false,"backgroundPlay":true,"blockAds":false,"debug":true,"hideShorts":true,"host":"app","pipButton":true}"#),
            "the settings are written as JSON, keys in order")
    }

    func testOnlyTheFilterScriptIsAccepted() {
        let header = "// ==UserScript==\n// @name         Longform for YouTube\n// @version      1.2.3\n// ==/UserScript==\n"
        let body = "const GIVEN = /*__LONGFORM_CONFIG__*/{};\n"
        XCTAssertEqual(EngineStore.validVersion(of: header + body), "1.2.3")
        // No place for the settings.
        XCTAssertNil(EngineStore.validVersion(of: header + "const GIVEN = {};\n"))
        // Another script.
        XCTAssertNil(EngineStore.validVersion(of: header.replacingOccurrences(of: "Longform for YouTube", with: "Something else") + body))
        // No version, or not a version.
        XCTAssertNil(EngineStore.validVersion(of: header.replacingOccurrences(of: "// @version      1.2.3\n", with: "") + body))
        XCTAssertNil(EngineStore.validVersion(of: header.replacingOccurrences(of: "1.2.3", with: "1.2.3-beta") + body))
        // Not a userscript at all: an error page, for instance.
        XCTAssertNil(EngineStore.validVersion(of: "<html><body>Not found</body></html>"))
        XCTAssertNil(EngineStore.validVersion(of: ""))
        // A version named after the header ended does not count.
        XCTAssertNil(EngineStore.validVersion(
            of: "// ==UserScript==\n// @name Longform\n// ==/UserScript==\n// @version 9.9.9\n" + body))
    }

    func testVersionsAreOrderedByNumber() {
        XCTAssertEqual(EngineStore.compare("0.10.0", "0.9.0"), .orderedDescending)
        XCTAssertEqual(EngineStore.compare("0.9.0", "0.10.0"), .orderedAscending)
        XCTAssertEqual(EngineStore.compare("1.0", "1.0.0"), .orderedSame)
        XCTAssertEqual(EngineStore.compare("1.0.1", "1.0"), .orderedDescending)
        XCTAssertTrue(EngineStore.isVersion("0.1.0"))
        XCTAssertTrue(EngineStore.isVersion("12"))
        XCTAssertFalse(EngineStore.isVersion(""))
        XCTAssertFalse(EngineStore.isVersion("1..2"))
        XCTAssertFalse(EngineStore.isVersion("1.2.x"))
        XCTAssertFalse(EngineStore.isVersion("1.2.3.4.5"))
        XCTAssertFalse(EngineStore.isVersion("1234567"))
    }

    func testTheEngineIsToldTheUsersChoices() {
        let config = settings.engineConfig
        XCTAssertEqual(config["host"] as? String, "app")
        XCTAssertEqual(config["blockAds"] as? Bool, false)
        XCTAssertEqual(config["hideShorts"] as? Bool, true)
        XCTAssertEqual(config["debug"] as? Bool, true)
        XCTAssertEqual(config.count, 7)
    }
}
