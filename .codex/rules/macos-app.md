# Regla macOS App

- Rust, Tauri 2 y Svelte 5 en preferencias. Todo lo demás usa AppKit, Carbon, Accessibility y ServiceManagement mediante `objc2`.
- Preferencias corre en su propio proceso (`src-tauri`) y termina con su ventana. El proceso de fondo (`crates/agent`) no usa Tauri ni WebKit.
- `crates/core` no admite `unsafe`. En los demás crates, cada bloque `unsafe` lleva un comentario `SAFETY`.
- Los cambios de estado pasan por `commands.rs`; la interfaz solo muestra el estado que envía Rust.
- Los textos viven en `crates/core/src/localization.rs`. Después de cambiarlos: `cargo run -p ssvl-core --example texts > src/lib/texts.json`.
- Los colores salen de las variables de `src/app.css`.
- El único uso de red es `src-tauri/src/update.rs`: consulta los releases de la app en GitHub. Se puede apagar, no envía datos del usuario y nunca descarga ni instala sin un clic. No agregar otro, ni cargar código de red en el proceso de fondo.
- Una actualización solo se instala con firma válida para la versión que anuncia. No debilitar eso, ni guardar la clave privada en el repositorio o en un log.
- No agregar dependencias sin necesidad clara.
- Probar Accessibility con el bundle `.app`.
- Mantener `LSUIElement` para que la app viva en menu bar.
- Firmar con el certificado local `Screen size vlv local`; la firma ad-hoc pierde el permiso de Accesibilidad en cada build y no se publica.
