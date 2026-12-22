# screen-size-vlv Development

Usa esta skill para cambios de producto, UI o comportamiento en `screen-size-vlv`.

## Contexto

La app mueve y redimensiona la ventana frontal usando Accessibility APIs. El MVP mantiene solo cuatro acciones: `left`, `right`, `center` y `fullScreen`.

## Procedimiento

1. Lee `AGENTS.md`, `docs/architecture.md` y las reglas en `.codex/rules/`.
2. Ubica el cambio en el componente correcto:
   - Reglas, ajustes y textos: `crates/core/src/`.
   - Atajos globales: `crates/agent/src/hotkeys.rs`; grabación en `src-tauri/src/recorder.rs`.
   - Movimiento de ventanas: `crates/agent/src/window_manager.rs`, `crates/macos/src/accessibility.rs`, `screens.rs`.
   - Preferencias: `src/`, `src-tauri/src/commands.rs`, `window.rs`.
   - Overlay: `crates/agent/src/overlay.rs`.
   - Menú de la barra: `crates/agent/src/status_item.rs`.
   - Empaquetado: `scripts/package-app.sh`, `src-tauri/tauri.conf.json`, `src-tauri/Info.plist`.
3. Conserva los defaults actuales salvo que el usuario pida cambiarlos:
   - `⌃⌘←`: Left.
   - `⌃⌘→`: Right.
   - `⌃⌘↓`: Center.
   - `⌃⌘↑`: Full Screen.
4. Valida con los comandos de `.codex/rules/validation.md`.
5. Si tocaste empaquetado o APIs macOS sensibles, valida tambien `./scripts/package-app.sh` y `codesign --verify --deep --strict 'dist/Screen size vlv.app'`.

## Criterios

- No agregues acciones no solicitadas.
- Mantén textos sincronizados en ingles y Espanol (Mexico).
- No abras la app con `open` sin aprobacion del usuario.
- No publiques, no hagas push y no reemplaces guia generada en silencio.
