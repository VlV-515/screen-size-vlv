<!-- code-kit-vlv:start -->
# Instrucciones Para Agentes

Proyecto: screen-size-vlv

Comportamiento predeterminado:

- Usa Caveman en modo `ultra` cuando Caveman esté instalado.
- Lee los archivos existentes antes de editar.
- Mantén las secciones generadas administradas por `code-kit-vlv`; deja las notas manuales fuera de los marcadores generados.
- No sobrescribas archivos del usuario en silencio.
- No hagas push ni publiques salvo que se pida explícitamente.

Validación:

- `swift build`
- `./scripts/package-app.sh`
- `git diff --check`
<!-- code-kit-vlv:end -->

## Contexto Del Proyecto

`screen-size-vlv` es una app nativa de macOS para acomodar la ventana frontal con atajos globales. El alcance actual es deliberadamente pequeno: izquierda, derecha, centro y pantalla completa, preferencias generales, selector de idioma y overlay visual.

Puntos clave para agentes:

- La app usa SwiftPM, SwiftUI, AppKit, Carbon hotkeys, Accessibility APIs y ServiceManagement.
- Los permisos de Accesibilidad se prueban con el bundle `.app`, no solo con el binario de SwiftPM.
- Mantén fuera del alcance margins, partitions, spaces, quarters, SnapBack y configuraciones avanzadas hasta que el usuario lo pida.
- El idioma por defecto de la app es ingles; la UI permite cambiar a Espanol (Mexico).
- No abras la app con `open` salvo que el usuario lo pida o apruebe, porque lanza GUI.

## Mapa De Documentacion

- `.codex/README.md`: entrada rapida para Codex.
- `.codex/rules/`: reglas persistentes del proyecto.
- `.codex/skills/`: playbooks locales reutilizables.
- `.codex/agents/`: roles sugeridos para dividir trabajo.
- `docs/architecture.md`: mapa tecnico de la app.
- `docs/local-testing.md`: flujo de prueba local empaquetando la app.
- `docs/commands.md`: comandos operativos.
