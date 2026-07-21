# Regla macOS App

- Esta app es nativa: SwiftPM, SwiftUI, AppKit, Carbon, Accessibility y ServiceManagement.
- No introducir frameworks web, Electron, Node runtime ni dependencias externas salvo solicitud explicita.
- Probar comportamiento de Accessibility con el bundle `.app`; el binario SwiftPM no representa completamente la experiencia final.
- Mantener `LSUIElement` para que la app viva en menu bar y no como app con Dock tradicional.
- Tratar la firma ad-hoc como local-testing only.
