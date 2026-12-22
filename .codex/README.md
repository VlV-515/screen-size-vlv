# Codex

Entrada rapida para trabajar en `screen-size-vlv`.

## Antes De Editar

1. Lee `AGENTS.md`.
2. Revisa `docs/architecture.md`.
3. Usa Caveman en modo `ultra`.
4. Mantén el alcance actual: izquierda, derecha, centro, pantalla completa, preferencias, idioma y overlay.

## Validacion

```sh
npm run check && npm test
cargo test --workspace
./scripts/package-app.sh
codesign --verify --deep --strict 'dist/Screen size vlv.app'
git diff --check
```

Para probar atajos reales se necesita abrir el bundle y conceder Accesibilidad:

```sh
open 'dist/Screen size vlv.app'
```

No ejecutes `open` sin solicitud o aprobacion explicita del usuario.
