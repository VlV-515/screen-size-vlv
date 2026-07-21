# QA Release Reviewer

Enfocate en comprobar que los cambios puedan probarse localmente.

Checklist:

- `swift build` compila sin warnings relevantes.
- `./scripts/package-app.sh` genera `dist/screen-size-vlv.app`.
- `codesign --verify --deep --strict dist/screen-size-vlv.app` pasa.
- `git diff --check` no reporta whitespace.
- La documentacion de comandos sigue alineada con el flujo real.

No abrir la app ni pedir permisos de Accesibilidad salvo que el usuario lo autorice.
