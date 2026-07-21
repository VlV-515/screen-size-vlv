import Foundation

enum LanguageCode: String, CaseIterable, Identifiable, Codable {
    case english = "en"
    case spanishMexico = "es-MX"

    var id: String { rawValue }

    var pickerTitle: String {
        switch self {
        case .english:
            "🇺🇸 English"
        case .spanishMexico:
            "🇲🇽 Español (México)"
        }
    }
}

enum LocalizedKey {
    case appName
    case general
    case shortcuts
    case about
    case application
    case appearance
    case accessibility
    case language
    case launchAtLogin
    case showPreferencesOnLaunch
    case showMenuBarIcon
    case showTooltips
    case showOverlay
    case shortcutsEnabled
    case left
    case right
    case center
    case fullScreen
    case shortcut
    case record
    case recording
    case clear
    case restoreDefaults
    case andResizeTo
    case absoluteSize
    case relativeToScreenSize
    case widthShort
    case heightShort
    case preferences
    case aboutScreenSize
    case quit
    case requestAccessibility
    case accessibilityReady
    case accessibilityMissing
    case notSet
    case version
    case createdBy
    case githubProfile
    case projectOnGitHub
    case mitLicense
    case copyright
}

extension SettingsStore {
    func t(_ key: LocalizedKey) -> String {
        switch language {
        case .english:
            return englishText(key)
        case .spanishMexico:
            return spanishText(key)
        }
    }

    func title(for action: WindowAction) -> String {
        switch action {
        case .left:
            t(.left)
        case .right:
            t(.right)
        case .center:
            t(.center)
        case .fullScreen:
            t(.fullScreen)
        }
    }

    private func englishText(_ key: LocalizedKey) -> String {
        switch key {
        case .appName: "screen-size-vlv"
        case .general: "General"
        case .shortcuts: "Shortcuts"
        case .about: "About"
        case .application: "Application"
        case .appearance: "Appearance"
        case .accessibility: "Accessibility"
        case .language: "Language"
        case .launchAtLogin: "Start screen-size-vlv automatically at login"
        case .showPreferencesOnLaunch: "Show preferences on launch"
        case .showMenuBarIcon: "Show screen-size-vlv in menu bar"
        case .showTooltips: "Show tooltips in preferences"
        case .showOverlay: "Show visual action overlay"
        case .shortcutsEnabled: "Enable shortcuts"
        case .left: "Left"
        case .right: "Right"
        case .center: "Center"
        case .fullScreen: "Full Screen"
        case .shortcut: "Shortcut"
        case .record: "Record"
        case .recording: "Press shortcut"
        case .clear: "Clear"
        case .restoreDefaults: "Restore Defaults"
        case .andResizeTo: "And Resize To..."
        case .absoluteSize: "Absolute Size"
        case .relativeToScreenSize: "Relative to Screen Size"
        case .widthShort: "w"
        case .heightShort: "h"
        case .preferences: "Preferences..."
        case .aboutScreenSize: "About screen-size-vlv"
        case .quit: "Quit screen-size-vlv"
        case .requestAccessibility: "Request Accessibility Access"
        case .accessibilityReady: "Accessibility access is enabled"
        case .accessibilityMissing: "Accessibility access is required"
        case .notSet: "Not set"
        case .version: "Version"
        case .createdBy: "Created by VLV"
        case .githubProfile: "GitHub Profile"
        case .projectOnGitHub: "Project on GitHub"
        case .mitLicense: "MIT License"
        case .copyright: "Copyright © 2026 VLV. Released under the MIT License."
        }
    }

    private func spanishText(_ key: LocalizedKey) -> String {
        switch key {
        case .appName: "screen-size-vlv"
        case .general: "General"
        case .shortcuts: "Atajos"
        case .about: "Acerca de"
        case .application: "Aplicación"
        case .appearance: "Apariencia"
        case .accessibility: "Accesibilidad"
        case .language: "Idioma"
        case .launchAtLogin: "Iniciar screen-size-vlv automáticamente al entrar"
        case .showPreferencesOnLaunch: "Mostrar preferencias al abrir"
        case .showMenuBarIcon: "Mostrar screen-size-vlv en la barra de menú"
        case .showTooltips: "Mostrar ayudas en preferencias"
        case .showOverlay: "Mostrar aviso visual de la acción"
        case .shortcutsEnabled: "Activar atajos"
        case .left: "Izquierda"
        case .right: "Derecha"
        case .center: "Centro"
        case .fullScreen: "Pantalla completa"
        case .shortcut: "Atajo"
        case .record: "Grabar"
        case .recording: "Presiona el atajo"
        case .clear: "Limpiar"
        case .restoreDefaults: "Restaurar"
        case .andResizeTo: "Y redimensionar a..."
        case .absoluteSize: "Tamano absoluto"
        case .relativeToScreenSize: "Relativo al tamano de pantalla"
        case .widthShort: "a"
        case .heightShort: "h"
        case .preferences: "Preferencias..."
        case .aboutScreenSize: "Acerca de screen-size-vlv"
        case .quit: "Salir de screen-size-vlv"
        case .requestAccessibility: "Solicitar acceso de Accesibilidad"
        case .accessibilityReady: "El acceso de Accesibilidad está activo"
        case .accessibilityMissing: "Se requiere acceso de Accesibilidad"
        case .notSet: "Sin asignar"
        case .version: "Versión"
        case .createdBy: "Creado por VLV"
        case .githubProfile: "Perfil de GitHub"
        case .projectOnGitHub: "Proyecto en GitHub"
        case .mitLicense: "Licencia MIT"
        case .copyright: "Copyright © 2026 VLV. Publicado bajo la licencia MIT."
        }
    }
}
