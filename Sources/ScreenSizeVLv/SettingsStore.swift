import AppKit
import Foundation

final class SettingsStore: ObservableObject {
    @Published var language: LanguageCode {
        didSet { defaults.set(language.rawValue, forKey: Keys.language) }
    }
    @Published var launchAtLogin: Bool {
        didSet { defaults.set(launchAtLogin, forKey: Keys.launchAtLogin) }
    }
    @Published var showPreferencesOnLaunch: Bool {
        didSet { defaults.set(showPreferencesOnLaunch, forKey: Keys.showPreferencesOnLaunch) }
    }
    @Published var showMenuBarIcon: Bool {
        didSet { defaults.set(showMenuBarIcon, forKey: Keys.showMenuBarIcon) }
    }
    @Published var showTooltips: Bool {
        didSet { defaults.set(showTooltips, forKey: Keys.showTooltips) }
    }
    @Published var showVisualOverlay: Bool {
        didSet { defaults.set(showVisualOverlay, forKey: Keys.showVisualOverlay) }
    }
    @Published var shortcutsEnabled: Bool {
        didSet { defaults.set(shortcutsEnabled, forKey: Keys.shortcutsEnabled) }
    }
    @Published private var shortcuts: [WindowAction: KeyboardShortcut] {
        didSet { saveShortcuts() }
    }
    @Published var recordingAction: WindowAction?

    private let defaults: UserDefaults

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults

        let storedLanguage = defaults.string(forKey: Keys.language).flatMap(LanguageCode.init(rawValue:))
        language = storedLanguage ?? .english
        launchAtLogin = defaults.object(forKey: Keys.launchAtLogin) as? Bool ?? false
        showPreferencesOnLaunch = defaults.object(forKey: Keys.showPreferencesOnLaunch) as? Bool ?? false
        showMenuBarIcon = defaults.object(forKey: Keys.showMenuBarIcon) as? Bool ?? true
        showTooltips = defaults.object(forKey: Keys.showTooltips) as? Bool ?? true
        showVisualOverlay = defaults.object(forKey: Keys.showVisualOverlay) as? Bool ?? true
        shortcutsEnabled = defaults.object(forKey: Keys.shortcutsEnabled) as? Bool ?? true

        if let data = defaults.data(forKey: Keys.shortcuts),
           let decoded = try? JSONDecoder().decode([WindowAction: KeyboardShortcut].self, from: data) {
            shortcuts = decoded
        } else {
            shortcuts = Dictionary(uniqueKeysWithValues: WindowAction.allCases.map { ($0, $0.defaultShortcut) })
        }
    }

    func shortcut(for action: WindowAction) -> KeyboardShortcut? {
        shortcuts[action]
    }

    func startRecording(_ action: WindowAction) {
        recordingAction = action
    }

    func capture(event: NSEvent) {
        guard let action = recordingAction else {
            return
        }

        defer {
            recordingAction = nil
        }

        guard let shortcut = KeyboardShortcut.from(event: event) else {
            return
        }

        shortcuts[action] = shortcut
    }

    func clearShortcut(for action: WindowAction) {
        shortcuts[action] = nil
    }

    func restoreDefaultShortcuts() {
        shortcuts = Dictionary(uniqueKeysWithValues: WindowAction.allCases.map { ($0, $0.defaultShortcut) })
        shortcutsEnabled = true
    }

    private func saveShortcuts() {
        guard let data = try? JSONEncoder().encode(shortcuts) else {
            return
        }
        defaults.set(data, forKey: Keys.shortcuts)
    }

    private enum Keys {
        static let language = "language"
        static let launchAtLogin = "launchAtLogin"
        static let showPreferencesOnLaunch = "showPreferencesOnLaunch"
        static let showMenuBarIcon = "showMenuBarIcon"
        static let showTooltips = "showTooltips"
        static let showVisualOverlay = "showVisualOverlay"
        static let shortcutsEnabled = "shortcutsEnabled"
        static let shortcuts = "shortcuts"
    }
}
