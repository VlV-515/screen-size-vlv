# Arquitectura

Screen size vlv es una app de menu bar (`LSUIElement`) en Rust, con preferencias en Tauri 2 y Svelte 5.

## Componentes

`crates/core`, reglas puras con `#![forbid(unsafe_code)]`:

- `geometry.rs`: cálculo del marco, conversión de coordenadas y miniaturas.
- `shortcut.rs`: símbolos, equivalentes de menú y formato guardado.
- `settings.rs`: ajustes, valores por defecto y límites.
- `localization.rs`: textos en inglés y español (México).

`src-tauri`, integración con macOS:

- `lib.rs`: arranque, ejecución de acciones y actualización general.
- `model.rs`, `store.rs`: estado y `NSUserDefaults`.
- `hotkeys.rs`: atajos globales con Carbon. `recorder.rs`: captura de un atajo nuevo.
- `window_manager.rs`, `accessibility.rs`, `screens.rs`: ventana destino y pantallas.
- `overlay.rs`: panel nativo que no toma el foco.
- `tray.rs`, `preferences.rs`, `login_item.rs`, `links.rs`: menú, ventana, inicio de sesión y páginas web permitidas.
- `commands.rs`: lo que la interfaz puede pedir.

`src`, interfaz: `lib/app.svelte.ts` guarda el estado recibido, `lib/logic.ts` las reglas sin pantalla y `lib/demo.ts` las respuestas ficticias para el navegador.

## Flujo de acción

1. Carbon entrega el atajo, o el usuario elige la acción en el menú.
2. `window_manager` obtiene la ventana enfocada de la app frontal.
3. `screens` elige la pantalla que contiene el centro de la ventana y convierte su área visible a coordenadas de Accessibility.
4. `core::target_frame` calcula el marco.
5. Se escriben posición y tamaño; el overlay informa el resultado.

## Decisiones

- **Coordenadas**: `NSScreen` mide desde abajo a la izquierda y Accessibility desde arriba a la izquierda. Todo se convierte en `screens.rs`.
- **Estado**: Rust es la única fuente. La interfaz pide cambios y recibe el estado completo.
- **Memoria**: la ventana de preferencias se destruye al cerrarla.
- **Compatibilidad**: se conservan el bundle ID, las claves y los formatos de la versión Swift.
- **Hilo principal**: comandos, menús, atajos y overlay corren ahí.

## Fuera de alcance

Margins, partitions, spaces, cuartos de pantalla, SnapBack, mover entre monitores y AppleScript.
