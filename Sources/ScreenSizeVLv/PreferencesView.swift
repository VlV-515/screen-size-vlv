import AppKit
import SwiftUI

final class PreferencesWindowController: NSWindowController {
    private let settings: SettingsStore
    private let presentation = PreferencesPresentation()

    init(settings: SettingsStore) {
        self.settings = settings

        let rootView = PreferencesView(settings: settings, presentation: presentation)
        let hostingView = NSHostingView(rootView: rootView)
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 620, height: 720),
            styleMask: [.titled, .closable, .miniaturizable],
            backing: .buffered,
            defer: false
        )
        window.contentView = hostingView
        window.title = settings.t(.preferences)
        window.center()

        super.init(window: window)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        nil
    }

    func show(tab: PreferencesTab? = nil) {
        if let tab {
            presentation.selectedTab = tab
        }
        refreshTitle()
        window?.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }

    func refreshTitle() {
        window?.title = settings.t(.preferences)
    }
}

enum PreferencesTab: String, CaseIterable, Identifiable {
    case general
    case shortcuts
    case about

    var id: String { rawValue }
}

final class PreferencesPresentation: ObservableObject {
    @Published var selectedTab: PreferencesTab = .general
}

struct PreferencesView: View {
    @ObservedObject var settings: SettingsStore
    @ObservedObject var presentation: PreferencesPresentation

    var body: some View {
        VStack(spacing: 0) {
            Picker("", selection: $presentation.selectedTab) {
                Label(settings.t(.general), systemImage: "gearshape").tag(PreferencesTab.general)
                Label(settings.t(.shortcuts), systemImage: "command").tag(PreferencesTab.shortcuts)
                Label(settings.t(.about), systemImage: "info.circle").tag(PreferencesTab.about)
            }
            .pickerStyle(.segmented)
            .labelStyle(.titleAndIcon)
            .padding([.horizontal, .top], 18)
            .padding(.bottom, 14)

            Divider()

            Group {
                switch presentation.selectedTab {
                case .general:
                    GeneralPane(settings: settings)
                case .shortcuts:
                    ShortcutsPane(settings: settings)
                case .about:
                    AboutPane(settings: settings)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        }
        .frame(width: 620, height: 720)
        .background(KeyCaptureView(isActive: settings.recordingAction != nil) { event in
            settings.capture(event: event)
        })
    }
}

private struct AboutPane: View {
    @ObservedObject var settings: SettingsStore

    private let appRepositoryURL = URL(string: "https://github.com/VlV-515/screen-size-vlv")!
    private let profileURL = URL(string: "https://github.com/VlV-515")!
    private let licenseURL = URL(string: "https://github.com/VlV-515/screen-size-vlv/blob/main/LICENSE")!

    private var version: String {
        Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "1.1.0"
    }

    var body: some View {
        VStack(spacing: 0) {
            Spacer(minLength: 36)

            Image(nsImage: NSApp.applicationIconImage)
                .resizable()
                .interpolation(.high)
                .frame(width: 88, height: 88)

            Text(settings.t(.appName))
                .font(.system(size: 24, weight: .semibold))
                .padding(.top, 14)

            Text("\(settings.t(.version)) \(version)")
                .foregroundStyle(.secondary)
                .padding(.top, 4)

            Divider()
                .frame(maxWidth: 360)
                .padding(.vertical, 28)

            Text(settings.t(.createdBy))
                .foregroundStyle(.secondary)

            HStack(spacing: 12) {
                AboutLink(title: settings.t(.githubProfile), systemImage: "person.crop.circle", url: profileURL)
                AboutLink(title: settings.t(.projectOnGitHub), systemImage: "chevron.left.forwardslash.chevron.right", url: appRepositoryURL)
                AboutLink(title: settings.t(.mitLicense), systemImage: "doc.text", url: licenseURL)
            }
            .padding(.top, 14)

            Spacer()

            Divider()
                .frame(maxWidth: 360)

            Text(settings.t(.copyright))
                .font(.footnote)
                .foregroundStyle(.secondary)
                .padding(.top, 14)
                .padding(.bottom, 24)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .padding(.horizontal, 24)
    }
}

private struct AboutLink: View {
    let title: String
    let systemImage: String
    let url: URL

    var body: some View {
        Link(destination: url) {
            Label(title, systemImage: systemImage)
                .frame(minWidth: 100)
        }
        .buttonStyle(.bordered)
    }
}

private struct GeneralPane: View {
    @ObservedObject var settings: SettingsStore

    var body: some View {
        Form {
            Section(settings.t(.language)) {
                Picker(settings.t(.language), selection: $settings.language) {
                    ForEach(LanguageCode.allCases) { language in
                        Text(language.pickerTitle).tag(language)
                    }
                }
                .labelsHidden()
            }

            Section(settings.t(.application)) {
                Toggle(settings.t(.launchAtLogin), isOn: $settings.launchAtLogin)
                Toggle(settings.t(.showPreferencesOnLaunch), isOn: $settings.showPreferencesOnLaunch)
            }

            Section(settings.t(.appearance)) {
                Toggle(settings.t(.showMenuBarIcon), isOn: $settings.showMenuBarIcon)
                Toggle(settings.t(.showTooltips), isOn: $settings.showTooltips)
                Toggle(settings.t(.showOverlay), isOn: $settings.showVisualOverlay)
            }

            Section(settings.t(.accessibility)) {
                HStack {
                    Image(systemName: AccessibilityPermission.isTrusted ? "checkmark.circle.fill" : "exclamationmark.triangle.fill")
                        .foregroundStyle(AccessibilityPermission.isTrusted ? .green : .orange)
                    Text(AccessibilityPermission.isTrusted ? settings.t(.accessibilityReady) : settings.t(.accessibilityMissing))
                    Spacer()
                    Button(settings.t(.requestAccessibility)) {
                        AccessibilityPermission.request()
                    }
                }
            }

            HStack {
                Spacer()
                Button(settings.t(.quit)) {
                    NSApp.terminate(nil)
                }
            }
        }
        .formStyle(.grouped)
        .padding(16)
    }
}

private struct ShortcutsPane: View {
    @ObservedObject var settings: SettingsStore

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            Toggle(settings.t(.shortcutsEnabled), isOn: $settings.shortcutsEnabled)

            VStack(spacing: 10) {
                ForEach(WindowAction.allCases) { action in
                    VStack(alignment: .leading, spacing: 8) {
                        ShortcutRow(settings: settings, action: action)

                        if action == .center {
                            CenterSizingOptions(settings: settings)
                                .padding(.leading, 157)
                        }
                    }
                }
            }

            Spacer()

            HStack {
                Spacer()
                Button(settings.t(.restoreDefaults)) {
                    settings.restoreDefaultShortcuts()
                }
            }
        }
        .padding(24)
    }
}

private struct CenterSizingOptions: View {
    @ObservedObject var settings: SettingsStore

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Toggle(settings.t(.andResizeTo), isOn: $settings.centerResizesWindow)

            RadioNumberRow(
                title: settings.t(.absoluteSize),
                mode: .absolute,
                selectedMode: $settings.centerSizingMode,
                isEnabled: settings.centerResizesWindow,
                width: $settings.centerAbsoluteWidth,
                height: $settings.centerAbsoluteHeight,
                widthRange: 240...10000,
                heightRange: 160...10000,
                widthSuffix: settings.t(.widthShort),
                heightSuffix: settings.t(.heightShort),
                showsPercent: false
            )

            RadioNumberRow(
                title: settings.t(.relativeToScreenSize),
                mode: .relative,
                selectedMode: $settings.centerSizingMode,
                isEnabled: settings.centerResizesWindow,
                width: $settings.centerRelativeWidthPercent,
                height: $settings.centerRelativeHeightPercent,
                widthRange: 10...100,
                heightRange: 10...100,
                widthSuffix: settings.t(.widthShort),
                heightSuffix: settings.t(.heightShort),
                showsPercent: true
            )
        }
    }
}

private struct RadioNumberRow: View {
    let title: String
    let mode: CenterSizingMode
    @Binding var selectedMode: CenterSizingMode
    let isEnabled: Bool
    @Binding var width: Double
    @Binding var height: Double
    let widthRange: ClosedRange<Double>
    let heightRange: ClosedRange<Double>
    let widthSuffix: String
    let heightSuffix: String
    let showsPercent: Bool

    var body: some View {
        HStack(spacing: 8) {
            Button {
                selectedMode = mode
            } label: {
                Image(systemName: selectedMode == mode ? "largecircle.fill.circle" : "circle")
                    .foregroundStyle(selectedMode == mode ? .orange : .secondary)
            }
            .buttonStyle(.plain)
            .disabled(!isEnabled)

            Text(title)
                .frame(width: 178, alignment: .leading)

            NumberField(value: $width, range: widthRange)
                .disabled(!isEnabled || selectedMode != mode)
            Text(showsPercent ? "%" : widthSuffix)
                .foregroundStyle(.secondary)
                .frame(width: 14, alignment: .leading)

            Text(widthSuffix)
                .foregroundStyle(.secondary)
                .opacity(showsPercent ? 1 : 0)

            NumberField(value: $height, range: heightRange)
                .disabled(!isEnabled || selectedMode != mode)
            Text(showsPercent ? "%" : heightSuffix)
                .foregroundStyle(.secondary)
                .frame(width: 14, alignment: .leading)

            Text(heightSuffix)
                .foregroundStyle(.secondary)
                .opacity(showsPercent ? 1 : 0)
        }
        .opacity(isEnabled ? 1 : 0.55)
    }
}

private struct NumberField: View {
    @Binding var value: Double
    let range: ClosedRange<Double>

    var body: some View {
        TextField("", value: clampedValue, format: .number.precision(.fractionLength(0)))
            .frame(width: 58)
            .multilineTextAlignment(.trailing)
            .textFieldStyle(.roundedBorder)
    }

    private var clampedValue: Binding<Double> {
        Binding {
            value
        } set: { newValue in
            value = min(max(newValue, range.lowerBound), range.upperBound)
        }
    }
}

private struct ShortcutRow: View {
    @ObservedObject var settings: SettingsStore
    let action: WindowAction

    var isRecording: Bool {
        settings.recordingAction == action
    }

    var body: some View {
        HStack(spacing: 12) {
            Text(settings.title(for: action))
                .frame(width: 145, alignment: .leading)

            Text(settings.shortcut(for: action)?.spacedDisplayText ?? settings.t(.notSet))
                .font(.system(.body, design: .monospaced))
                .kerning(3)
                .frame(maxWidth: .infinity, alignment: .center)
                .padding(.horizontal, 10)
                .padding(.vertical, 6)
                .background(
                    RoundedRectangle(cornerRadius: 6)
                        .fill(Color(nsColor: .textBackgroundColor))
                        .overlay(
                            RoundedRectangle(cornerRadius: 6)
                                .stroke(Color(nsColor: .separatorColor))
                        )
                )

            Button(isRecording ? settings.t(.recording) : settings.t(.record)) {
                settings.startRecording(action)
            }
            .frame(width: 112)
            .help(settings.showTooltips ? settings.t(.recording) : "")

            Button(settings.t(.clear)) {
                settings.clearShortcut(for: action)
            }
            .disabled(settings.shortcut(for: action) == nil)
        }
    }
}

private struct KeyCaptureView: NSViewRepresentable {
    let isActive: Bool
    let onCapture: (NSEvent) -> Void

    func makeNSView(context: Context) -> CaptureNSView {
        let view = CaptureNSView()
        view.onCapture = onCapture
        return view
    }

    func updateNSView(_ nsView: CaptureNSView, context: Context) {
        nsView.onCapture = onCapture
        nsView.isCapturing = isActive

        if isActive {
            DispatchQueue.main.async {
                nsView.window?.makeFirstResponder(nsView)
            }
        }
    }

    final class CaptureNSView: NSView {
        var onCapture: ((NSEvent) -> Void)?
        var isCapturing = false

        override var acceptsFirstResponder: Bool {
            true
        }

        override func keyDown(with event: NSEvent) {
            guard isCapturing else {
                super.keyDown(with: event)
                return
            }
            onCapture?(event)
        }
    }
}
