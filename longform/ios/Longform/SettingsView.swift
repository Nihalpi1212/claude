import SwiftUI

/// One line of the diagnostics list.
struct DiagnosticRow: Identifiable {
    let id = UUID()
    let name: String
    let value: String
}

@MainActor
final class SettingsModel: ObservableObject {
    @Published var rulesInUse: String
    @Published var updateStatus = ""
    @Published var isUpdating = false
    let diagnostics: [DiagnosticRow]

    var onReload: () -> Void = {}
    var onGoHome: () -> Void = {}
    var onEraseData: () -> Void = {}
    /// Called when the screen has gone away: the place to apply what was changed.
    var onClose: () -> Void = {}

    init(engine: EngineSource?, diagnostics: [DiagnosticRow]) {
        self.rulesInUse = SettingsModel.describe(engine)
        self.diagnostics = diagnostics
    }

    static func describe(_ engine: EngineSource?) -> String {
        guard let engine else { return "missing" }
        return engine.origin == .updated ? "\(engine.version) (downloaded)" : "\(engine.version) (built in)"
    }

    func updateRules() {
        guard !isUpdating else { return }
        isUpdating = true
        updateStatus = "Checking…"
        EngineStore.update(from: AppSettings.load().rulesURL) { [weak self] result in
            guard let self else { return }
            self.isUpdating = false
            switch result {
            case .success(.updated(let version)):
                self.updateStatus = "Downloaded version \(version). It takes effect when you close this screen."
                self.rulesInUse = SettingsModel.describe(EngineStore.active())
            case .success(.upToDate(let version)):
                self.updateStatus = "Nothing newer than \(version)."
            case .failure(let error):
                self.updateStatus = "Could not update: \(error.localizedDescription)"
            }
        }
    }
}

struct SettingsView: View {
    @ObservedObject var model: SettingsModel
    @Environment(\.dismiss) private var dismiss

    @AppStorage(AppSettings.Key.blockAds) private var blockAds = true
    @AppStorage(AppSettings.Key.hideShorts) private var hideShorts = true
    @AppStorage(AppSettings.Key.backgroundPlay) private var backgroundPlay = true
    @AppStorage(AppSettings.Key.pipButton) private var pipButton = true
    @AppStorage(AppSettings.Key.autoPip) private var autoPip = false
    @AppStorage(AppSettings.Key.autoUpdateRules) private var autoUpdateRules = false
    @AppStorage(AppSettings.Key.rulesURL) private var rulesURL = AppSettings.defaultRulesURL
    @AppStorage(AppSettings.Key.debug) private var debug = false

    @State private var confirmErase = false

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Toggle("Block ads", isOn: $blockAds)
                    Toggle("Hide Shorts", isOn: $hideShorts)
                } header: {
                    Text("Filtering")
                } footer: {
                    Text("Changes apply when you close this screen. The page reloads.")
                }

                Section {
                    Toggle("Keep playing in the background", isOn: $backgroundPlay)
                    Toggle("Picture in picture button", isOn: $pipButton)
                    Toggle("Picture in picture when leaving the app", isOn: $autoPip)
                } header: {
                    Text("Playback")
                } footer: {
                    Text("The last switch is experimental. It also reacts when Control Centre or a notification covers the app, because iOS does not say why the app stopped being in front.")
                }

                Section {
                    LabeledContent("In use", value: model.rulesInUse)
                    Button {
                        model.updateRules()
                    } label: {
                        HStack {
                            Text("Look for newer rules")
                            Spacer()
                            if model.isUpdating { ProgressView() }
                        }
                    }
                    .disabled(model.isUpdating)
                    if !model.updateStatus.isEmpty {
                        Text(model.updateStatus)
                            .font(.footnote)
                            .foregroundStyle(.secondary)
                    }
                    Toggle("Look once a day", isOn: $autoUpdateRules)
                    TextField("Rules address", text: $rulesURL, axis: .vertical)
                        .font(.footnote)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                        .keyboardType(.URL)
                    if rulesURL != AppSettings.defaultRulesURL {
                        Button("Use the original address") { rulesURL = AppSettings.defaultRulesURL }
                    }
                } header: {
                    Text("Filter rules")
                } footer: {
                    Text("YouTube changes its site often, and the rules have to follow. They are a script that runs inside YouTube's pages, also while you are signed in, so only use an address that you control.")
                }

                Section {
                    Button("Reload the page") {
                        model.onReload()
                        dismiss()
                    }
                    Button("Go to the home page") {
                        model.onGoHome()
                        dismiss()
                    }
                    Button("Sign out and erase site data", role: .destructive) {
                        confirmErase = true
                    }
                }

                Section {
                    ForEach(model.diagnostics) { row in
                        LabeledContent(row.name, value: row.value)
                    }
                    Toggle("Show the engine's notes on the page", isOn: $debug)
                } header: {
                    Text("Diagnostics")
                }

                Section {
                    Text("Longform shows YouTube's own mobile site and filters it on this device. It is not made by, or connected with, YouTube or Google. Open this screen by holding two fingers on the page, or from the app icon's menu.")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }
            }
            .navigationTitle("Longform")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") { dismiss() }
                }
            }
            .confirmationDialog(
                "Erase cookies and site data? You will be signed out of YouTube in this app.",
                isPresented: $confirmErase,
                titleVisibility: .visible
            ) {
                Button("Erase", role: .destructive) {
                    model.onEraseData()
                    dismiss()
                }
                Button("Cancel", role: .cancel) {}
            }
        }
        .onDisappear { model.onClose() }
    }
}
