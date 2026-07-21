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
    @Published var centerResizesWindow: Bool {
        didSet { defaults.set(centerResizesWindow, forKey: Keys.centerResizesWindow) }
    }
    @Published var centerSizingMode: CenterSizingMode {
        didSet { defaults.set(centerSizingMode.rawValue, forKey: Keys.centerSizingMode) }
    }
    @Published var centerAbsoluteWidth: Double {
        didSet { defaults.set(centerAbsoluteWidth, forKey: Keys.centerAbsoluteWidth) }
    }
    @Published var centerAbsoluteHeight: Double {
        didSet { defaults.set(centerAbsoluteHeight, forKey: Keys.centerAbsoluteHeight) }
    }
    @Published var centerRelativeWidthPercent: Double {
        didSet { defaults.set(centerRelativeWidthPercent, forKey: Keys.centerRelativeWidthPercent) }
    }
    @Published var centerRelativeHeightPercent: Double {
        didSet { defaults.set(centerRelativeHeightPercent, forKey: Keys.centerRelativeHeightPercent) }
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
        centerResizesWindow = defaults.object(forKey: Keys.centerResizesWindow) as? Bool ?? true
        centerSizingMode = defaults.string(forKey: Keys.centerSizingMode).flatMap(CenterSizingMode.init(rawValue:)) ?? .relative
        centerAbsoluteWidth = defaults.object(forKey: Keys.centerAbsoluteWidth) as? Double ?? 800
        centerAbsoluteHeight = defaults.object(forKey: Keys.centerAbsoluteHeight) as? Double ?? 600
        centerRelativeWidthPercent = defaults.object(forKey: Keys.centerRelativeWidthPercent) as? Double ?? 85
        centerRelativeHeightPercent = defaults.object(forKey: Keys.centerRelativeHeightPercent) as? Double ?? 90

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

    var centerConfiguration: CenterConfiguration {
        CenterConfiguration(
            resizesWindow: centerResizesWindow,
            mode: centerSizingMode,
            absoluteWidth: centerAbsoluteWidth.clamped(to: 240...10000),
            absoluteHeight: centerAbsoluteHeight.clamped(to: 160...10000),
            relativeWidthPercent: centerRelativeWidthPercent.clamped(to: 10...100),
            relativeHeightPercent: centerRelativeHeightPercent.clamped(to: 10...100)
        )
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
        static let centerResizesWindow = "centerResizesWindow"
        static let centerSizingMode = "centerSizingMode"
        static let centerAbsoluteWidth = "centerAbsoluteWidth"
        static let centerAbsoluteHeight = "centerAbsoluteHeight"
        static let centerRelativeWidthPercent = "centerRelativeWidthPercent"
        static let centerRelativeHeightPercent = "centerRelativeHeightPercent"
        static let shortcuts = "shortcuts"
    }
}

private extension Comparable {
    func clamped(to range: ClosedRange<Self>) -> Self {
        min(max(self, range.lowerBound), range.upperBound)
    }
}
