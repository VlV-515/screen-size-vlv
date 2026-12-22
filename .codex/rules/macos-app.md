# Regla macOS App

- Rust, Tauri 2 y Svelte 5 en preferencias. Todo lo demás usa AppKit, Carbon, Accessibility y ServiceManagement mediante `objc2`.
- La ventana web existe solo mientras Preferencias está abierta. No mantener webviews ocultos.
- `crates/core` no admite `unsafe`. En `src-tauri`, cada bloque `unsafe` lleva un comentario `SAFETY`.
- Los cambios de estado pasan por `commands.rs`; la interfaz solo muestra el estado que envía Rust.
- Los textos viven en `crates/core/src/localization.rs`. Después de cambiarlos: `cargo run -p ssvl-core --example texts > src/lib/texts.json`.
- Los colores salen de las variables de `src/app.css`.
- No agregar dependencias sin necesidad clara.
- Probar Accessibility con el bundle `.app`.
- Mantener `LSUIElement` para que la app viva en menu bar.
- Tratar la firma ad-hoc como local-testing only.
