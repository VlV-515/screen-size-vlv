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

Firmar la actualización de la app que está en `dist/` (pide la contraseña de la clave):

```sh
./scripts/package-update.sh
```

Notas:

- `open 'dist/Screen size vlv.app'` lanza GUI y puede pedir permisos de Accesibilidad.
- El bundle se firma con `CODESIGN_IDENTITY`, o con el certificado de `./scripts/local-certificate.sh`, o ad-hoc si no hay ninguno. Solo los dos primeros conservan el permiso de Accesibilidad entre builds. Ver [release.md](release.md#signing-policy).
- La versión vive en `package.json`; `Cargo.toml` debe coincidir.
- El bloque generado de arriba aún menciona `swift build`, que ya solo aplica en `legacy/swift`.
- Los íconos salen de `Support/AppIcon.svg` y `Support/TrayIcon.svg`. Después de editarlos: `python3 scripts/generate-app-icon.py`.
