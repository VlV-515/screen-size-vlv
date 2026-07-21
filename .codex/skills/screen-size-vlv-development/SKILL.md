# screen-size-vlv Development

Usa esta skill para cambios de producto, UI o comportamiento en `screen-size-vlv`.

## Contexto

La app mueve y redimensiona la ventana frontal usando Accessibility APIs. El MVP mantiene solo cuatro acciones: `left`, `right`, `center` y `fullScreen`.

## Procedimiento

1. Lee `AGENTS.md`, `docs/architecture.md` y las reglas en `.codex/rules/`.
2. Ubica el cambio en el componente correcto:
   - Hotkeys: `HotKeyManager.swift`, `Models.swift`, `SettingsStore.swift`.
   - Movimiento de ventanas: `WindowManager.swift`.
   - Preferencias: `PreferencesView.swift`, `Localization.swift`.
   - Overlay: `OverlayPresenter.swift`.
   - Empaquetado: `scripts/package-app.sh`, `Support/Info.plist`.
3. Conserva los defaults actuales salvo que el usuario pida cambiarlos:
   - `⌃⌘←`: Left.
   - `⌃⌘→`: Right.
   - `⌃⌘↓`: Center.
   - `⌃⌘↑`: Full Screen.
4. Valida con `swift build` y `git diff --check`.
5. Si tocaste empaquetado o APIs macOS sensibles, valida tambien `./scripts/package-app.sh` y `codesign --verify --deep --strict dist/screen-size-vlv.app`.

## Criterios

- No agregues acciones no solicitadas.
- Mantén textos sincronizados en ingles y Espanol (Mexico).
- No abras la app con `open` sin aprobacion del usuario.
- No publiques, no hagas push y no reemplaces guia generada en silencio.
