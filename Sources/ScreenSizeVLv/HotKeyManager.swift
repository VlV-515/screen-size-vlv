import Carbon
import Foundation

private var activeHotKeyManager: HotKeyManager?

final class HotKeyManager {
    private let settings: SettingsStore
    private let handler: (WindowAction) -> Void
    private var registeredHotKeys: [EventHotKeyRef] = []
    private var eventHandlerRef: EventHandlerRef?
    private var actionsByIdentifier: [UInt32: WindowAction] = [:]

    init(settings: SettingsStore, handler: @escaping (WindowAction) -> Void) {
        self.settings = settings
        self.handler = handler
        activeHotKeyManager = self
        installEventHandler()
    }

    deinit {
        unregisterAll()
        if let eventHandlerRef {
            RemoveEventHandler(eventHandlerRef)
        }
    }

    func reload() {
        unregisterAll()

        guard settings.shortcutsEnabled else {
            return
        }

        for action in WindowAction.allCases {
            guard let shortcut = settings.shortcut(for: action) else {
                continue
            }

            var hotKeyRef: EventHotKeyRef?
            let identifier = EventHotKeyID(
                signature: fourCharacterCode("SSVL"),
                id: action.hotKeyIdentifier
            )

            let status = RegisterEventHotKey(
                shortcut.keyCode,
                shortcut.modifiers,
                identifier,
                GetApplicationEventTarget(),
                0,
                &hotKeyRef
            )

            if status == noErr, let hotKeyRef {
                registeredHotKeys.append(hotKeyRef)
                actionsByIdentifier[action.hotKeyIdentifier] = action
            }
        }
    }

    func unregisterAll() {
        for hotKey in registeredHotKeys {
            UnregisterEventHotKey(hotKey)
        }
        registeredHotKeys.removeAll()
        actionsByIdentifier.removeAll()
    }

    private func installEventHandler() {
        var eventSpec = EventTypeSpec(
            eventClass: OSType(kEventClassKeyboard),
            eventKind: UInt32(kEventHotKeyPressed)
        )

        InstallEventHandler(
            GetApplicationEventTarget(),
            { _, event, _ in
                guard let event else {
                    return noErr
                }

                var hotKeyID = EventHotKeyID()
                let status = GetEventParameter(
                    event,
                    EventParamName(kEventParamDirectObject),
                    EventParamType(typeEventHotKeyID),
                    nil,
                    MemoryLayout<EventHotKeyID>.size,
                    nil,
                    &hotKeyID
                )

                if status == noErr {
                    activeHotKeyManager?.handle(identifier: hotKeyID.id)
                }

                return noErr
            },
            1,
            &eventSpec,
            nil,
            &eventHandlerRef
        )
    }

    private func handle(identifier: UInt32) {
        guard let action = actionsByIdentifier[identifier] else {
            return
        }
        handler(action)
    }
}
