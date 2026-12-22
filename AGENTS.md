<!-- code-kit-vlv:start -->
# Instrucciones Para Agentes

Proyecto: Screen size vlv

Comportamiento predeterminado:

- Usa Caveman en modo `ultra` cuando Caveman esté instalado.
- Lee los archivos existentes antes de editar.
- Mantén las secciones generadas administradas por `code-kit-vlv`; deja las notas manuales fuera de los marcadores generados.
- No sobrescribas archivos del usuario en silencio.
- No hagas push ni publiques salvo que se pida explícitamente.

Validación:

- `npm run check`
- `npm test`
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `./scripts/package-app.sh`
- `git diff --check`
<!-- code-kit-vlv:end -->

## Contexto Del Proyecto

Screen size vlv es una app de macOS en Rust, Tauri 2 y Svelte 5 para acomodar la ventana frontal con atajos globales. El alcance actual es deliberadamente pequeno: izquierda, derecha, centro y pantalla completa, preferencias generales, selector de idioma y overlay visual.

Puntos clave para agentes:

- `crates/core` contiene las reglas, sin `unsafe`. `crates/agent` es el proceso de fondo: atajos, ventanas, overlay y barra de menú, sin Tauri. `crates/macos` tiene lo que comparten los dos procesos. `src-tauri` y `src` son la ventana de preferencias, que termina al cerrarse.
- `legacy/swift` conserva la versión 1.2.0. No se modifica.
- La paleta Ayu vive en `src/app.css` y es la misma de Nexus. El overlay nativo repite esos valores en `crates/agent/src/overlay.rs`.
- Las preferencias conservan las claves y formatos de la versión Swift.
- Los permisos de Accesibilidad se prueban con el bundle `.app`, no con `tauri dev`.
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
