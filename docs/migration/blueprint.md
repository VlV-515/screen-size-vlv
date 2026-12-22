# Blueprint: migración de Swift a Rust

Generado con la skill `migrate-to-rust` (etapa 1).

## 1. Auditoría y bugs latentes

10 archivos Swift, 1,426 líneas de código, 0.2 % de comentarios, 0 tests.

| Bug latente | Origen | En Rust |
| :-- | :-- | :-- |
| `NSScreen.visibleFrame` (origen abajo-izquierda) se escribe en `AXPosition` (origen arriba-izquierda) sin invertir Y | `WindowManager.swift` | Corregido: `Rect::flipped` en `core`, usado por `src-tauri/src/screens.rs` |
| Los atajos registrados siguen activos mientras se graba uno nuevo | `AppDelegate.swift` | Corregido: los atajos se suspenden durante la grabación |
| Ocultar el icono del menú puede dejar sin acceso a preferencias | `AppDelegate.swift` | Corregido: abrir la app otra vez muestra Preferencias |
| `kAXTrustedCheckOptionPrompt.takeRetainedValue()` libera una constante global ajena | `WindowManager.swift` | Corregido por diseño |

## 2. Arquitectura

- `crates/core` (`ssvl-core`): lógica pura, `#![forbid(unsafe_code)]`.
- `src-tauri` (`screen-size-vlv`): AppKit, Accessibility, Carbon y ServiceManagement.
- `src`: ventana de preferencias en Svelte con la paleta Ayu.

El primer diseño usaba AppKit para las preferencias. Se cambió a Tauri a petición del usuario, para tener control del diseño con CSS y la misma identidad que Nexus.

| Swift | Destino |
| :-- | :-- |
| `Models.swift` | `core/src/{action,shortcut,error}.rs` |
| `WindowManager.swift` | `core/src/geometry.rs`, `src-tauri/src/{window_manager,accessibility,screens}.rs` |
| `SettingsStore.swift` | `core/src/settings.rs`, `src-tauri/src/{store,model}.rs` |
| `Localization.swift` | `core/src/localization.rs` |
| `HotKeyManager.swift` | `src-tauri/src/{hotkeys,recorder}.rs` |
| `LaunchAtLoginController.swift` | `src-tauri/src/login_item.rs` |
| `OverlayPresenter.swift` | `src-tauri/src/overlay.rs` |
| `PreferencesView.swift` | `src/`, `src-tauri/src/{commands,preferences}.rs` |
| `AppDelegate.swift`, `main.swift` | `src-tauri/src/{lib,tray}.rs` |

## 3. API

Antes: `windowManager.perform(action, centerConfiguration:)`, con el cálculo en métodos privados.
Después: `ssvl_core::target_frame(action, visible, current, &center)`, función pura y testeable.

## 4. Pruebas y paridad

Tests unitarios, doc-tests y `proptest` en `core`. El código Swift original se compila en un arnés sin GUI y se compara bit a bit con Rust: geometría, atajos, textos y formato JSON de preferencias. Resultado: 20,000 semillas, 2,240 combinaciones de atajo y 6,000 listas de atajos sin diferencias. Solo cambian dos textos en español, corregidos a propósito ("Tamaño").

## 5. Excepciones a la skill

- **`unsafe`**: SwiftUI, AppKit, AX y Carbon son APIs de C/Objective-C. `forbid(unsafe_code)` en toda la app es imposible; se aplica al crate `core`.
- **`soa_simd` y `pgo_lto`**: no aplican. La app calcula un rectángulo por pulsación; no hay bucle caliente que optimizar.

## 6. Orden

Core, capa macOS, paridad, empaquetado. El código Swift queda en `legacy/swift`.
