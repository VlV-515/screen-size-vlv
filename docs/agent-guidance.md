<!-- code-kit-vlv:start -->
# Guía Para Agentes

`code-kit-vlv` inicializa guía para Codex, Claude y OpenCode sin reemplazar archivos escritos por el usuario en silencio.

Agentes seleccionados: codex

Idioma de la guía: Español

Modo predeterminado de Caveman: `ultra`

UI/UX Pro: habilitado con poda según stack
<!-- code-kit-vlv:end -->

## Estructura Recomendada

Este repositorio usa una capa de documentacion para agentes alrededor de una app Rust con Tauri:

- `AGENTS.md` es la entrada principal.
- `.codex/project-brief.md` resume el proyecto.
- `.codex/rules/` contiene reglas durables.
- `.codex/skills/` contiene playbooks tecnicos.
- `.codex/agents/` contiene roles sugeridos para trabajo delegado o revisiones.
- `docs/` contiene documentacion humana que tambien sirve como contexto para agentes.

Antes de editar codigo, revisa `AGENTS.md`, `docs/architecture.md`, `docs/commands.md` y la skill local de desarrollo de Screen size vlv.
