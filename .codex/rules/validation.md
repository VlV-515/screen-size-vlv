# Regla De Validacion

Validacion minima antes de cerrar cambios:

```sh
npm run check
npm test
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
git diff --check
```

Para cambios que afecten empaquetado, permisos, hotkeys, overlay, menu bar o launch-at-login, tambien ejecutar:

```sh
./scripts/package-app.sh
codesign --verify --deep --strict 'dist/Screen size vlv.app'
```
