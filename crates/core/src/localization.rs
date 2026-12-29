//! User-facing text in English and Spanish (Mexico).

/// Interface language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    /// English, the default.
    English,
    /// Spanish (Mexico).
    SpanishMexico,
}

impl Language {
    /// Every language, in menu order.
    pub const ALL: [Self; 2] = [Self::English, Self::SpanishMexico];

    /// Stable code used in the stored preferences.
    pub fn raw_value(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::SpanishMexico => "es-MX",
        }
    }

    /// Parses a stored code.
    pub fn from_raw(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.raw_value() == raw)
    }

    /// Name shown in the language menu.
    pub fn picker_title(self) -> &'static str {
        match self {
            Self::English => "🇺🇸 English",
            Self::SpanishMexico => "🇲🇽 Español (México)",
        }
    }
}

/// Identifies a user-facing text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)] // The names mirror the English texts below.
pub enum Text {
    AppName,
    General,
    Shortcuts,
    About,
    Application,
    Appearance,
    Accessibility,
    Language,
    LaunchAtLogin,
    ShowPreferencesOnLaunch,
    ShowMenuBarIcon,
    ShowTooltips,
    ShowOverlay,
    ShortcutsEnabled,
    Left,
    Right,
    Center,
    FullScreen,
    Shortcut,
    Record,
    Recording,
    Clear,
    RestoreDefaults,
    AndResizeTo,
    AbsoluteSize,
    RelativeToScreenSize,
    WidthShort,
    HeightShort,
    Preferences,
    AboutScreenSize,
    Quit,
    RequestAccessibility,
    AccessibilityReady,
    AccessibilityMissing,
    NotSet,
    Version,
    CreatedBy,
    GithubProfile,
    ProjectOnGitHub,
    MitLicense,
    Copyright,
    Theme,
    ThemeDark,
    ThemeLight,
    ThemeSystem,
    Width,
    Height,
    Cancel,
    RecordingHint,
    MenuBarIconHint,
    LoginApproval,
    AccessibilityHint,
    Updates,
    CheckForUpdates,
    UpdateAvailable,
    LookForUpdates,
    LookForUpdatesHint,
    CheckNow,
    Checking,
    UpdateNone,
    UpdateTitle,
    UpdateRestart,
    UpdateNow,
    Downloading,
    Installing,
    UpdateOff,
    UpdateNetworkError,
    UpdateSignatureError,
    UpdateError,
}

impl Text {
    /// Every text key.
    pub const ALL: [Self; 69] = [
        Self::AppName,
        Self::General,
        Self::Shortcuts,
        Self::About,
        Self::Application,
        Self::Appearance,
        Self::Accessibility,
        Self::Language,
        Self::LaunchAtLogin,
        Self::ShowPreferencesOnLaunch,
        Self::ShowMenuBarIcon,
        Self::ShowTooltips,
        Self::ShowOverlay,
        Self::ShortcutsEnabled,
        Self::Left,
        Self::Right,
        Self::Center,
        Self::FullScreen,
        Self::Shortcut,
        Self::Record,
        Self::Recording,
        Self::Clear,
        Self::RestoreDefaults,
        Self::AndResizeTo,
        Self::AbsoluteSize,
        Self::RelativeToScreenSize,
        Self::WidthShort,
        Self::HeightShort,
        Self::Preferences,
        Self::AboutScreenSize,
        Self::Quit,
        Self::RequestAccessibility,
        Self::AccessibilityReady,
        Self::AccessibilityMissing,
        Self::NotSet,
        Self::Version,
        Self::CreatedBy,
        Self::GithubProfile,
        Self::ProjectOnGitHub,
        Self::MitLicense,
        Self::Copyright,
        Self::Theme,
        Self::ThemeDark,
        Self::ThemeLight,
        Self::ThemeSystem,
        Self::Width,
        Self::Height,
        Self::Cancel,
        Self::RecordingHint,
        Self::MenuBarIconHint,
        Self::LoginApproval,
        Self::AccessibilityHint,
        Self::Updates,
        Self::CheckForUpdates,
        Self::UpdateAvailable,
        Self::LookForUpdates,
        Self::LookForUpdatesHint,
        Self::CheckNow,
        Self::Checking,
        Self::UpdateNone,
        Self::UpdateTitle,
        Self::UpdateRestart,
        Self::UpdateNow,
        Self::Downloading,
        Self::Installing,
        Self::UpdateOff,
        Self::UpdateNetworkError,
        Self::UpdateSignatureError,
        Self::UpdateError,
    ];

    /// Key used by the web interface: the variant name in camel case.
    pub fn key(self) -> String {
        let name = format!("{self:?}");
        name[..1].to_ascii_lowercase() + &name[1..]
    }
}

/// Returns a text in the given language.
///
/// ```
/// use ssvl_core::{text, Language, Text};
/// assert_eq!(text(Language::SpanishMexico, Text::Left), "Izquierda");
/// ```
pub fn text(language: Language, key: Text) -> &'static str {
    match language {
        Language::English => english(key),
        Language::SpanishMexico => spanish(key),
    }
}

fn english(key: Text) -> &'static str {
    match key {
        Text::AppName => "Screen size vlv",
        Text::General => "General",
        Text::Shortcuts => "Shortcuts",
        Text::About => "About",
        Text::Application => "Application",
        Text::Appearance => "Appearance",
        Text::Accessibility => "Accessibility",
        Text::Language => "Language",
        Text::LaunchAtLogin => "Start Screen size vlv automatically at login",
        Text::ShowPreferencesOnLaunch => "Show preferences on launch",
        Text::ShowMenuBarIcon => "Show Screen size vlv in menu bar",
        Text::ShowTooltips => "Show tooltips in preferences",
        Text::ShowOverlay => "Show visual action overlay",
        Text::ShortcutsEnabled => "Enable shortcuts",
        Text::Left => "Left",
        Text::Right => "Right",
        Text::Center => "Center",
        Text::FullScreen => "Full Screen",
        Text::Shortcut => "Shortcut",
        Text::Record => "Record",
        Text::Recording => "Press shortcut",
        Text::Clear => "Clear",
        Text::RestoreDefaults => "Restore Defaults",
        Text::AndResizeTo => "And Resize To...",
        Text::AbsoluteSize => "Absolute Size",
        Text::RelativeToScreenSize => "Relative to Screen Size",
        Text::WidthShort => "w",
        Text::HeightShort => "h",
        Text::Preferences => "Preferences...",
        Text::AboutScreenSize => "About Screen size vlv",
        Text::Quit => "Quit Screen size vlv",
        Text::RequestAccessibility => "Request Accessibility Access",
        Text::AccessibilityReady => "Accessibility access is enabled",
        Text::AccessibilityMissing => "Accessibility access is required",
        Text::NotSet => "Not set",
        Text::Version => "Version",
        Text::CreatedBy => "Created by VLV",
        Text::GithubProfile => "GitHub Profile",
        Text::ProjectOnGitHub => "Project on GitHub",
        Text::MitLicense => "MIT License",
        Text::Copyright => "Copyright © 2026 VLV. Released under the MIT License.",
        Text::Theme => "Theme",
        Text::ThemeDark => "Dark",
        Text::ThemeLight => "Light",
        Text::ThemeSystem => "System",
        Text::Width => "Width",
        Text::Height => "Height",
        Text::Cancel => "Cancel",
        Text::RecordingHint => "Use at least one modifier key. Esc cancels.",
        Text::MenuBarIconHint => "If you hide it, open the app again to return here.",
        Text::LoginApproval => "Allow it in System Settings, under Login Items.",
        Text::AccessibilityHint => "macOS asks for it so the app can move other windows.",
        Text::Updates => "Updates",
        Text::CheckForUpdates => "Check for Updates...",
        Text::UpdateAvailable => "Update Available...",
        Text::LookForUpdates => "Look for updates",
        Text::LookForUpdatesHint => "On opening the app and every 6 hours. It asks GitHub for the latest release, sends no data about you, and installs nothing on its own.",
        Text::CheckNow => "Check now",
        Text::Checking => "Checking...",
        Text::UpdateNone => "You have the latest version.",
        Text::UpdateTitle => "A new version is available",
        Text::UpdateRestart => "The app restarts. Your settings stay.",
        Text::UpdateNow => "Update and restart",
        Text::Downloading => "Downloading",
        Text::Installing => "Installing...",
        Text::UpdateOff => "This build does not update itself. Download new versions from GitHub.",
        Text::UpdateNetworkError => "The update could not be read from GitHub.",
        Text::UpdateSignatureError => "The update does not have a valid signature from the author, so it was not installed.",
        Text::UpdateError => "The update could not be installed.",
    }
}

fn spanish(key: Text) -> &'static str {
    match key {
        Text::AppName => "Screen size vlv",
        Text::General => "General",
        Text::Shortcuts => "Atajos",
        Text::About => "Acerca de",
        Text::Application => "Aplicación",
        Text::Appearance => "Apariencia",
        Text::Accessibility => "Accesibilidad",
        Text::Language => "Idioma",
        Text::LaunchAtLogin => "Iniciar Screen size vlv automáticamente al entrar",
        Text::ShowPreferencesOnLaunch => "Mostrar preferencias al abrir",
        Text::ShowMenuBarIcon => "Mostrar Screen size vlv en la barra de menú",
        Text::ShowTooltips => "Mostrar ayudas en preferencias",
        Text::ShowOverlay => "Mostrar aviso visual de la acción",
        Text::ShortcutsEnabled => "Activar atajos",
        Text::Left => "Izquierda",
        Text::Right => "Derecha",
        Text::Center => "Centro",
        Text::FullScreen => "Pantalla completa",
        Text::Shortcut => "Atajo",
        Text::Record => "Grabar",
        Text::Recording => "Presiona el atajo",
        Text::Clear => "Limpiar",
        Text::RestoreDefaults => "Restaurar",
        Text::AndResizeTo => "Y redimensionar a...",
        Text::AbsoluteSize => "Tamaño absoluto",
        Text::RelativeToScreenSize => "Relativo al tamaño de pantalla",
        Text::WidthShort => "a",
        Text::HeightShort => "h",
        Text::Preferences => "Preferencias...",
        Text::AboutScreenSize => "Acerca de Screen size vlv",
        Text::Quit => "Salir de Screen size vlv",
        Text::RequestAccessibility => "Solicitar acceso de Accesibilidad",
        Text::AccessibilityReady => "El acceso de Accesibilidad está activo",
        Text::AccessibilityMissing => "Se requiere acceso de Accesibilidad",
        Text::NotSet => "Sin asignar",
        Text::Version => "Versión",
        Text::CreatedBy => "Creado por VLV",
        Text::GithubProfile => "Perfil de GitHub",
        Text::ProjectOnGitHub => "Proyecto en GitHub",
        Text::MitLicense => "Licencia MIT",
        Text::Copyright => "Copyright © 2026 VLV. Publicado bajo la licencia MIT.",
        Text::Theme => "Tema",
        Text::ThemeDark => "Oscuro",
        Text::ThemeLight => "Claro",
        Text::ThemeSystem => "Sistema",
        Text::Width => "Ancho",
        Text::Height => "Alto",
        Text::Cancel => "Cancelar",
        Text::RecordingHint => "Usa al menos una tecla modificadora. Esc cancela.",
        Text::MenuBarIconHint => "Si lo ocultas, vuelve a abrir la app para regresar aquí.",
        Text::LoginApproval => "Permítelo en Ajustes del Sistema, en Ítems de inicio.",
        Text::AccessibilityHint => "macOS lo pide para que la app pueda mover otras ventanas.",
        Text::Updates => "Actualizaciones",
        Text::CheckForUpdates => "Buscar actualizaciones...",
        Text::UpdateAvailable => "Actualización disponible...",
        Text::LookForUpdates => "Buscar actualizaciones",
        Text::LookForUpdatesHint => "Al abrir la app y cada 6 horas. Consulta en GitHub la última versión, no envía datos tuyos y no instala nada por su cuenta.",
        Text::CheckNow => "Buscar ahora",
        Text::Checking => "Buscando...",
        Text::UpdateNone => "Tienes la versión más reciente.",
        Text::UpdateTitle => "Hay una versión nueva",
        Text::UpdateRestart => "La app se reinicia. Tus ajustes se quedan.",
        Text::UpdateNow => "Actualizar y reiniciar",
        Text::Downloading => "Descargando",
        Text::Installing => "Instalando...",
        Text::UpdateOff => "Esta compilación no se actualiza sola. Descarga las versiones nuevas desde GitHub.",
        Text::UpdateNetworkError => "No se pudo consultar la actualización en GitHub.",
        Text::UpdateSignatureError => "La actualización no tiene una firma válida del autor, así que no se instaló.",
        Text::UpdateError => "No se pudo instalar la actualización.",
    }
}

/// All texts as JSON, `{ language: { key: text } }`, for `src/lib/texts.json`.
pub fn texts_json() -> String {
    let texts = |l| Text::ALL.iter().map(|k| (k.key(), text(l, *k).into())).collect();
    let all: serde_json::Map<String, serde_json::Value> = Language::ALL
        .iter()
        .map(|l| (l.raw_value().to_owned(), serde_json::Value::Object(texts(*l))))
        .collect();
    serde_json::to_string_pretty(&all).expect("plain strings always serialize") + "\n"
}
