# QA Release Reviewer

Enfocate en comprobar que los cambios puedan probarse localmente.

Checklist:

- `cargo test --workspace`, `cargo clippy`, `npm run check` y `npm test` pasan sin warnings.
- `./scripts/package-app.sh` genera `'dist/Screen size vlv.app'`.
- `codesign --verify --deep --strict 'dist/Screen size vlv.app'` pasa.
- `git diff --check` no reporta whitespace.
- La documentacion de comandos sigue alineada con el flujo real.

No abrir la app ni pedir permisos de Accesibilidad salvo que el usuario lo autorice.
