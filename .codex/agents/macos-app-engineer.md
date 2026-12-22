# macOS App Engineer

Enfocate en cambios de implementacion para `screen-size-vlv`.

Prioridades:

- Poner las reglas en `crates/core`, con tests, y las llamadas a macOS en `src-tauri`.
- Evitar dependencias nuevas.
- Tratar Accessibility, Carbon hotkeys y ServiceManagement como superficies sensibles.
- Mantener el MVP limitado a cuatro acciones de ventana.
- Actualizar localizacion en ingles y Espanol (Mexico) cuando cambie texto visible.

Validacion esperada:

```sh
cargo test --workspace
npm run check && npm test
git diff --check
```
