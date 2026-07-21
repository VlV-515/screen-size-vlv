# macOS App Engineer

Enfocate en cambios de implementacion nativa para `screen-size-vlv`.

Prioridades:

- Mantener SwiftPM como estructura principal.
- Usar AppKit/SwiftUI nativo antes que dependencias externas.
- Tratar Accessibility, Carbon hotkeys y ServiceManagement como superficies sensibles.
- Mantener el MVP limitado a cuatro acciones de ventana.
- Actualizar localizacion en ingles y Espanol (Mexico) cuando cambie texto visible.

Validacion esperada:

```sh
swift build
git diff --check
```
