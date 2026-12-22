import AppKit
import Carbon
import Foundation

enum WindowAction: String, CaseIterable, Identifiable, Codable {
    case left
    case right
    case center
    case fullScreen

    var id: String { rawValue }

    var hotKeyIdentifier: UInt32 {
        switch self {
        case .left: 1
        case .right: 2
        case .center: 3
        case .fullScreen: 4
        }
    }

    var overlayGlyph: String {
        switch self {
        case .left: "←"
        case .right: "→"
        case .center: "↔\n↕"
        case .fullScreen: "↖ ↗\n↙ ↘"
        }
    }

    var defaultShortcut: KeyboardShortcut {
        switch self {
        case .left:
            KeyboardShortcut(keyCode: 123, modifiers: UInt32(controlKey | cmdKey))
        case .right:
            KeyboardShortcut(keyCode: 124, modifiers: UInt32(controlKey | cmdKey))
        case .center:
            KeyboardShortcut(keyCode: 125, modifiers: UInt32(controlKey | cmdKey))
        case .fullScreen:
            KeyboardShortcut(keyCode: 126, modifiers: UInt32(controlKey | cmdKey))
        }
    }
}

struct KeyboardShortcut: Codable, Equatable {
    let keyCode: UInt32
    let modifiers: UInt32

    var displayText: String {
        displayParts.joined()
    }

    var spacedDisplayText: String {
        displayParts.joined(separator: " ")
    }

    var menuKeyEquivalent: String? {
        switch keyCode {
        case 0: "a"
        case 1: "s"
        case 2: "d"
        case 3: "f"
        case 4: "h"
        case 5: "g"
        case 6: "z"
        case 7: "x"
        case 8: "c"
        case 9: "v"
        case 11: "b"
        case 12: "q"
        case 13: "w"
        case 14: "e"
        case 15: "r"
        case 16: "y"
        case 17: "t"
        case 31: "o"
        case 32: "u"
        case 34: "i"
        case 35: "p"
        case 37: "l"
        case 38: "j"
        case 40: "k"
        case 45: "n"
        case 46: "m"
        case 49: " "
        case 123: "\u{F702}"
        case 124: "\u{F703}"
        case 125: "\u{F701}"
        case 126: "\u{F700}"
        default: nil
        }
    }

    var menuModifierFlags: NSEvent.ModifierFlags {
        var flags: NSEvent.ModifierFlags = []

        if modifiers & UInt32(controlKey) != 0 {
            flags.insert(.control)
        }
        if modifiers & UInt32(optionKey) != 0 {
            flags.insert(.option)
        }
        if modifiers & UInt32(shiftKey) != 0 {
            flags.insert(.shift)
        }
        if modifiers & UInt32(cmdKey) != 0 {
            flags.insert(.command)
        }

        return flags
    }

    private var displayParts: [String] {
        var parts: [String] = []

        if modifiers & UInt32(controlKey) != 0 {
            parts.append("⌃")
        }
        if modifiers & UInt32(optionKey) != 0 {
            parts.append("⌥")
        }
        if modifiers & UInt32(shiftKey) != 0 {
            parts.append("⇧")
        }
        if modifiers & UInt32(cmdKey) != 0 {
            parts.append("⌘")
        }

        parts.append(Self.keyName(for: keyCode))
        return parts
    }

    static func from(event: NSEvent) -> KeyboardShortcut? {
        let keyCode = UInt32(event.keyCode)
        guard keyCode != 53 else {
            return nil
        }

        let flags = event.modifierFlags.intersection(.deviceIndependentFlagsMask)
        var modifiers: UInt32 = 0

        if flags.contains(.control) {
            modifiers |= UInt32(controlKey)
        }
        if flags.contains(.option) {
            modifiers |= UInt32(optionKey)
        }
        if flags.contains(.shift) {
            modifiers |= UInt32(shiftKey)
        }
        if flags.contains(.command) {
            modifiers |= UInt32(cmdKey)
        }

        guard modifiers != 0 else {
            return nil
        }

        return KeyboardShortcut(keyCode: keyCode, modifiers: modifiers)
    }

    private static func keyName(for keyCode: UInt32) -> String {
        switch keyCode {
        case 0: "A"
        case 1: "S"
        case 2: "D"
        case 3: "F"
        case 4: "H"
        case 5: "G"
        case 6: "Z"
        case 7: "X"
        case 8: "C"
        case 9: "V"
        case 11: "B"
        case 12: "Q"
        case 13: "W"
        case 14: "E"
        case 15: "R"
        case 16: "Y"
        case 17: "T"
        case 31: "O"
        case 32: "U"
        case 34: "I"
        case 35: "P"
        case 37: "L"
        case 38: "J"
        case 40: "K"
        case 45: "N"
        case 46: "M"
        case 49: "Space"
        case 123: "←"
        case 124: "→"
        case 125: "↓"
        case 126: "↑"
        default: "#\(keyCode)"
        }
    }
}

enum CenterSizingMode: String, CaseIterable, Identifiable, Codable {
    case absolute
    case relative

    var id: String { rawValue }
}

struct CenterConfiguration {
    let resizesWindow: Bool
    let mode: CenterSizingMode
    let absoluteWidth: Double
    let absoluteHeight: Double
    let relativeWidthPercent: Double
    let relativeHeightPercent: Double
}

enum WindowManagerError: Error {
    case accessibilityRequired
    case noTargetApplication
    case noTargetWindow
    case cannotReadWindowFrame
    case cannotMoveWindow

    func localizedTitle(in language: LanguageCode) -> String {
        switch language {
        case .english:
            switch self {
            case .accessibilityRequired: "Accessibility Required"
            case .noTargetApplication: "No App"
            case .noTargetWindow: "No Window"
            case .cannotReadWindowFrame: "Cannot Read Window"
            case .cannotMoveWindow: "Cannot Move Window"
            }
        case .spanishMexico:
            switch self {
            case .accessibilityRequired: "Falta Accesibilidad"
            case .noTargetApplication: "Sin App"
            case .noTargetWindow: "Sin Ventana"
            case .cannotReadWindowFrame: "No se pudo leer"
            case .cannotMoveWindow: "No se pudo mover"
            }
        }
    }
}

func fourCharacterCode(_ string: String) -> OSType {
    var result: OSType = 0
    for scalar in string.unicodeScalars.prefix(4) {
        result = (result << 8) + OSType(scalar.value)
    }
    return result
}
