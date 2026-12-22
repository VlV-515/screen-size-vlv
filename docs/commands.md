<!-- code-kit-vlv:start -->
# Comandos

Comandos comunes:

- `code-kit-vlv init`
- `code-kit-vlv doctor`
- `code-kit-vlv sync --dry-run`
- `code-kit-vlv add caveman`
- `swift build`
- `./scripts/package-app.sh`
- `git diff --check`
<!-- code-kit-vlv:end -->

## Desarrollo

Instalar dependencias (requiere Rust y Node.js 22 o posterior):

```sh
npm ci
```

Revisar la interfaz en un navegador, con datos ficticios:

```sh
npm run dev
```

Validación final antes de commit:

```sh
npm run check
npm test
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
./scripts/package-app.sh
git diff --check
```

Después de cambiar textos en `crates/core/src/localization.rs`:

```sh
cargo run -p ssvl-core --example texts > src/lib/texts.json
```

Notas:

- `open 'dist/Screen size vlv.app'` lanza GUI y puede pedir permisos de Accesibilidad.
- El bundle usa firma ad-hoc; sirve para pruebas locales, no para distribución pública final.
- La versión vive en `package.json`; `Cargo.toml` debe coincidir.
- El bloque generado de arriba aún menciona `swift build`, que ya solo aplica en `legacy/swift`.
- Los íconos salen de `Support/AppIcon.svg` y `Support/TrayIcon.svg`. Después de editarlos: `python3 scripts/generate-app-icon.py`.
