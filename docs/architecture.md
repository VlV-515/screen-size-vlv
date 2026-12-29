# Arquitectura

Screen size vlv es una app de menu bar (`LSUIElement`) en Rust nativo, con preferencias en Tauri 2 y Svelte 5.

## Dos procesos

La app son dos ejecutables dentro del mismo bundle:

- El **proceso de fondo** es el que abre macOS y vive en la barra de menú. No usa Tauri ni WebKit.
- **`preferences`** es la ventana, en Tauri. Se abre cuando hace falta y termina al cerrarla; así macOS recupera toda su memoria.

Se comunican con palabras, una por línea, definidas en `crates/core/src/link.rs`:

| Dirección | Palabras | Efecto |
| --- | --- | --- |
| Fondo a Preferencias, por stdin | `general`, `about`, `updates` | Muestra la ventana y la sección pedida; `updates` también busca |
| Fondo a Preferencias, por stdin | `found` | Hay una versión nueva: la consulta y la muestra |
| Preferencias a fondo, por stdout | `changed` | Vuelve a leer los ajustes y registra los atajos |
| Preferencias a fondo, por stdout | `recording` | Suspende los atajos mientras se graba uno |
| Preferencias a fondo, por stdout | `quit` | Cierra la app completa |
| Preferencias a fondo, por stdout | `found`, `latest` | Cambia el menú según haya o no una versión nueva |

Los ajustes viajan por `NSUserDefaults`, no por el canal. Si un proceso muere, su canal se cierra: Preferencias termina, o el proceso de fondo vuelve a registrar los atajos.

## Actualizaciones

`tauri-plugin-updater` vive en `preferences`, el único programa con código de red. El proceso de fondo no lo carga:

- **Buscar**: al arrancar y cada 6 horas, el proceso de fondo ejecuta `preferences look`. Ese proceso no abre ventana ni WebKit, consulta `latest.json`, escribe `found` o `latest` y termina. Dura cerca de medio segundo y usa unos 8 MB; en reposo no queda nada. Si falla, no dice nada. Consultar desde el proceso de fondo costaba cerca de 1 MB permanente y una segunda comparación de versiones.
- **Instalar**: solo con un clic en Preferencias. El plugin toma como app la carpeta dos niveles arriba de `Contents/MacOS/preferences`, comprueba la firma y la versión, y cambia el bundle completo, con los dos programas.
- **Reabrir**: Preferencias escribe `quit` y espera a que se cierre su stdin, señal de que el proceso de fondo terminó. Entonces ejecuta `open -n` y termina. Así nunca hay dos copias con los mismos atajos. `-n` es necesario porque macOS también cuenta a Preferencias como la app.
- **Interrupciones**: cerrar la ventana durante la descarga la cancela. Desde que empieza a instalar, Preferencias sigue viva hasta terminar, aunque se cierre la ventana o la app.
- **Apagado**: sin `pubkey` en `tauri.conf.json`, o fuera de un `.app`, no busca ni instala.

## Componentes

`crates/core`, reglas puras con `#![forbid(unsafe_code)]`:

- `geometry.rs`: cálculo del marco, conversión de coordenadas y miniaturas.
- `shortcut.rs`: símbolos, equivalentes de menú y formato guardado.
- `settings.rs`: ajustes, valores por defecto y límites.
- `localization.rs`: textos en inglés y español (México).
- `link.rs`: palabras entre los dos procesos.

`crates/macos`, lo que ambos procesos usan de macOS:

- `store.rs`: ajustes en `NSUserDefaults`.
- `accessibility.rs`, `screens.rs`, `login_item.rs`: permiso y ventanas, pantallas e inicio de sesión.

`crates/agent`, proceso de fondo:

- `main.rs`: arranque, ejecución de acciones y actualización general. `delegate.rs`: eventos de la app y del menú.
- `hotkeys.rs`: atajos globales con Carbon.
- `window_manager.rs`: ventana destino.
- `overlay.rs`: panel nativo que no toma el foco.
- `updates.rs`: cuándo buscar versiones nuevas y qué se encontró.
- `status_item.rs`: ícono y menú. `preferences.rs`: abre y escucha a Preferencias.

`src-tauri`, proceso de Preferencias:

- `main.rs`: arranque y comunicación con el proceso de fondo. `window.rs`: la ventana.
- `commands.rs`: lo que la interfaz puede pedir. `model.rs`: estado.
- `update.rs`: busca, descarga, verifica e instala versiones nuevas. Único código de red.
- `recorder.rs`: captura de un atajo nuevo. `links.rs`: páginas web permitidas.

`src`, interfaz: `lib/app.svelte.ts` guarda el estado recibido, `lib/logic.ts` las reglas sin pantalla y `lib/demo.ts` las respuestas ficticias para el navegador.

## Flujo de acción

1. Carbon entrega el atajo, o el usuario elige la acción en el menú.
2. `window_manager` obtiene la ventana enfocada de la app frontal.
3. `screens` elige la pantalla que contiene el centro de la ventana y convierte su área visible a coordenadas de Accessibility.
4. `core::target_frame` calcula el marco.
5. Se escriben posición y tamaño; el overlay informa el resultado.

## Decisiones

- **Coordenadas**: `NSScreen` mide desde abajo a la izquierda y Accessibility desde arriba a la izquierda. Todo se convierte en `screens.rs`.
- **Estado**: Rust es la única fuente. La interfaz pide cambios y recibe el estado completo. Solo Preferencias escribe ajustes.
- **Ventana destino**: se ignoran las ventanas del propio bundle, porque Preferencias es otro proceso.
- **Permiso**: Preferencias usa el permiso de Accesibilidad del proceso de fondo que la abrió.
- **Firma**: la app se firma con un certificado propio. macOS liga a él el permiso de Accesibilidad, así que las actualizaciones lo conservan. Ver [release.md](release.md#signing-policy).
- **Compatibilidad**: se conservan el bundle ID, las claves y los formatos de la versión Swift.
- **Hilo principal**: en cada proceso, comandos, menús, atajos y overlay corren ahí. Los avisos del otro proceso llegan por un hilo que solo los reenvía.

## Fuera de alcance

Margins, partitions, spaces, cuartos de pantalla, SnapBack, mover entre monitores y AppleScript.
