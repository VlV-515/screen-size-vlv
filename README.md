# screen-size-vlv

App nativa de macOS para acomodar rapidamente la ventana frontal con atajos globales.

El alcance actual replica solo el uso necesario de SizeUp:

- Mover ventana a la izquierda.
- Mover ventana a la derecha.
- Centrar ventana al 85% x 90% del area visible.
- Usar pantalla completa dentro del area visible del monitor.
- Configurar los atajos desde Preferencias.
- Mostrar un overlay visual al ejecutar cada accion.
- Cambiar idioma entre `🇺🇸 English` y `🇲🇽 Espanol (Mexico)`.

## Requisitos

- macOS 13 o superior.
- SwiftPM / Xcode Command Line Tools.
- Permiso de Accesibilidad para mover ventanas de otras apps.

## Comandos

Compilar:

```sh
swift build
```

Empaquetar para pruebas locales:

```sh
./scripts/package-app.sh
```

Probar como app:

```sh
swift build && ./scripts/package-app.sh && open /Users/vlv/Sites/SideProjects/screen-size-vlv/dist/screen-size-vlv.app
```

## Atajos Por Defecto

- `⌃⌘←`: Left
- `⌃⌘→`: Right
- `⌃⌘↓`: Center
- `⌃⌘↑`: Full Screen

Los atajos se pueden cambiar desde Preferencias > Shortcuts.

## Documentacion

- `AGENTS.md`: instrucciones principales para agentes.
- `docs/architecture.md`: mapa tecnico.
- `docs/commands.md`: comandos de desarrollo y validacion.
- `docs/local-testing.md`: guia de prueba local.
- `.codex/`: reglas, skills y roles para Codex.
