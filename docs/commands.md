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

## Desarrollo Swift

Compilar en modo debug:

```sh
swift build
```

Empaquetar app local:

```sh
./scripts/package-app.sh
```

Flujo de prueba manual:

```sh
swift build && ./scripts/package-app.sh && open '/Users/vlv/Sites/SideProjects/screen-size-vlv/dist/Screen size vlv.app'
```

Validacion final antes de commit:

```sh
swift build
./scripts/package-app.sh
codesign --verify --deep --strict 'dist/Screen size vlv.app'
git diff --check
```

Notas:

- `open '.../dist/Screen size vlv.app'` lanza GUI y puede pedir permisos de Accesibilidad.
- El bundle empaquetado usa firma ad-hoc; sirve para pruebas locales, no para distribucion publica final.
- Si Swift falla por cache de `~/.cache/clang` o `~/Library/Caches/org.swift.swiftpm`, reintenta solo el build con permisos elevados del entorno.
