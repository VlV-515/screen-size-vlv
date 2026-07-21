import AppKit
import Combine
import SwiftUI

final class AppDelegate: NSObject, NSApplicationDelegate {
    private let settings = SettingsStore()
    private let windowManager = WindowManager()
    private lazy var overlayPresenter = OverlayPresenter(settings: settings)
    private var hotKeyManager: HotKeyManager?
    private var statusItem: NSStatusItem?
    private var preferencesWindowController: PreferencesWindowController?
    private var cancellables = Set<AnyCancellable>()

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.setActivationPolicy(.accessory)

        hotKeyManager = HotKeyManager(settings: settings) { [weak self] action in
            self?.perform(action)
        }

        configureStatusItem()
        bindSettings()
        hotKeyManager?.reload()
        LaunchAtLoginController.sync(enabled: settings.launchAtLogin)

        if settings.showPreferencesOnLaunch {
            showPreferences()
        }
    }

    func applicationWillTerminate(_ notification: Notification) {
        hotKeyManager?.unregisterAll()
    }

    private func bindSettings() {
        settings.objectWillChange
            .receive(on: RunLoop.main)
            .sink { [weak self] _ in
                DispatchQueue.main.async {
                    self?.hotKeyManager?.reload()
                    self?.configureStatusItem()
                    self?.preferencesWindowController?.refreshTitle()
                    LaunchAtLoginController.sync(enabled: self?.settings.launchAtLogin ?? false)
                }
            }
            .store(in: &cancellables)
    }

    private func perform(_ action: WindowAction) {
        switch windowManager.perform(action, centerConfiguration: settings.centerConfiguration) {
        case .success(let frame):
            overlayPresenter.show(action: action, screenFrame: frame)
        case .failure(let error):
            overlayPresenter.showMessage(error.localizedTitle(in: settings.language), screenFrame: NSScreen.main?.visibleFrame)
        }
    }

    private func configureStatusItem() {
        if settings.showMenuBarIcon {
            if statusItem == nil {
                statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
            }
            statusItem?.button?.image = NSImage(systemSymbolName: "rectangle.2.swap", accessibilityDescription: settings.t(.appName))
            statusItem?.button?.toolTip = settings.t(.appName)
            statusItem?.menu = makeMenu()
        } else if let statusItem {
            NSStatusBar.system.removeStatusItem(statusItem)
            self.statusItem = nil
        }
    }

    private func makeMenu() -> NSMenu {
        let menu = NSMenu()

        for action in WindowAction.allCases {
            let item = NSMenuItem(
                title: settings.title(for: action),
                action: #selector(handleMenuAction(_:)),
                keyEquivalent: ""
            )
            if let shortcut = settings.shortcut(for: action),
               let keyEquivalent = shortcut.menuKeyEquivalent {
                item.keyEquivalent = keyEquivalent
                item.keyEquivalentModifierMask = shortcut.menuModifierFlags
            }
            item.target = self
            item.representedObject = action.rawValue
            item.toolTip = settings.shortcut(for: action)?.spacedDisplayText ?? settings.t(.notSet)
            menu.addItem(item)
        }

        menu.addItem(.separator())

        let preferencesItem = NSMenuItem(
            title: settings.t(.preferences),
            action: #selector(showPreferencesFromMenu),
            keyEquivalent: ","
        )
        preferencesItem.target = self
        menu.addItem(preferencesItem)

        let aboutItem = NSMenuItem(
            title: settings.t(.aboutScreenSize),
            action: #selector(showAboutFromMenu),
            keyEquivalent: ""
        )
        aboutItem.target = self
        menu.addItem(aboutItem)

        menu.addItem(.separator())

        let quitItem = NSMenuItem(
            title: settings.t(.quit),
            action: #selector(quit),
            keyEquivalent: "q"
        )
        quitItem.target = self
        menu.addItem(quitItem)

        return menu
    }

    @objc private func handleMenuAction(_ sender: NSMenuItem) {
        guard let rawValue = sender.representedObject as? String,
              let action = WindowAction(rawValue: rawValue) else {
            return
        }
        perform(action)
    }

    @objc private func showPreferencesFromMenu() {
        showPreferences()
    }

    @objc private func showAboutFromMenu() {
        showPreferences(tab: .about)
    }

    @objc private func quit() {
        NSApp.terminate(nil)
    }

    private func showPreferences(tab: PreferencesTab? = nil) {
        if preferencesWindowController == nil {
            preferencesWindowController = PreferencesWindowController(settings: settings)
        }
        preferencesWindowController?.show(tab: tab)
    }
}
