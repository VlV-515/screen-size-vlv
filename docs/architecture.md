# Arquitectura

`screen-size-vlv` es una app macOS SwiftPM con politica de menu-bar (`LSUIElement`) y UI de preferencias en SwiftUI.

## Componentes

- `AppDelegate.swift`: arranque de la app, status item, menu, preferencias, hotkeys y overlay.
- `SettingsStore.swift`: preferencias persistidas en `UserDefaults`, incluyendo tamano de centrado.
- `HotKeyManager.swift`: registro de atajos globales con Carbon `RegisterEventHotKey`.
- `WindowManager.swift`: lectura y escritura de ventanas mediante Accessibility APIs.
- `OverlayPresenter.swift`: panel flotante no interactivo para avisos visuales.
- `PreferencesView.swift`: UI de General y Shortcuts.
- `Localization.swift`: textos en ingles y Espanol (Mexico).
- `LaunchAtLoginController.swift`: sincroniza inicio de sesion con `SMAppService`.

## Flujo De Accion

1. El usuario presiona un atajo global.
2. `HotKeyManager` traduce el identificador al `WindowAction`.
3. `WindowManager` obtiene la app frontal y su ventana enfocada con Accessibility.
4. Se calcula el frame objetivo dentro de `NSScreen.visibleFrame`; `Centro` usa la configuracion guardada de tamano absoluto, relativo o conserva el tamano actual.
5. Se actualizan posicion y tamano con `AXUIElementSetAttributeValue`.
6. `OverlayPresenter` muestra la accion si la preferencia esta activa.

## Restricciones Del MVP

No implementar todavia:

- Margins.
- Partitions.
- Spaces.
- Quarter screen actions.
- SnapBack.
- Multi-monitor move actions.
- AppleScript.

El objetivo es mantener la app cercana al uso real: cuatro acciones, configuracion de atajos y overlay.
