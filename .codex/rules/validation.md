# Regla De Validacion

Validacion minima antes de cerrar cambios:

```sh
swift build
git diff --check
```

Para cambios que afecten empaquetado, permisos, hotkeys, overlay, menu bar o launch-at-login, tambien ejecutar:

```sh
./scripts/package-app.sh
codesign --verify --deep --strict dist/screen-size-vlv.app
```

Si `swift build` falla por permisos de cache fuera del workspace, reintenta el mismo comando con el mecanismo de permisos del entorno. No cambies codigo por un error de cache de Swift/Clang.
