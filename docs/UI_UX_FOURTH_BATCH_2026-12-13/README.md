# UI/UX — cuarta tanda: storyboard y audio

Continuación de la [tercera tanda](../UI_UX_THIRD_BATCH_2026-12-13/README.md), según la [auditoría](../UI_UX_AUDIT_1.1.0_2026-12-13/INFORME.md). Estilo y versión 1.1.0 conservados. No cambia el formato nativo.

## Cambios

- **Notas completas del plano**: botón estable en el transporte, ventana con escena/plano y duración; accesible incluso con planos muy estrechos. Clic en una celda estrecha selecciona el plano y abre sus notas. Las notas en línea se conservan; su edición no alarga planos ni altera dibujos. El PDF sigue incluyéndolas.
- **Jerarquía de escenas y planos**: prefijos S/P además del nombre y color de escena. Insertar un plano muestra una línea antes/después del destino; el lado de la suelta decide dónde se coloca, incluso entre escenas.
- **Ripple trim** explícito: al cambiar duración se desplazan los planos siguientes, pero los clips de audio conservan sus posiciones. Duraciones en fotogramas y segundos. El arrastre de bordes sigue funcionando aunque el plano salga de la zona visible; Escape restaura su duración inicial.
- **Zoom en el cursor** con Ctrl/Cmd+rueda y gesto de zoom, compartido por planos y pistas. El slider conserva el punto central y Fit incluye todos los planos y el audio. El autodesplazamiento en bordes solo se activa durante arrastres, no al pulsar una nota o un espacio vacío.
- **Más espacio útil**: altura inicial adicional para varias pistas cuando hay suficiente espacio de pantalla; se respeta el tamaño de dibujo en portátiles y la altura que ajuste el usuario. Miniaturas y notas en línea algo más compactas. Nombres de pista recortados antes de los controles, con el nombre completo al pasar el ratón; cabecera de pista con anchura estable. El nombre del clip tiene una banda propia, separado de su forma de onda. Etiquetas y controles usan el color de texto del tema para mejorar su contraste en temas claros.
- **Audio** agrupa importar y añadir pistas; reproducción/grabación quedan en transporte. Importar explica que usa una pista vacía desbloqueada o crea otra. Grabación identifica inicio, nivel, dispositivo y destino en una pista de voz nueva. Stop muestra el estado de finalización y evita solicitudes repetidas. La toma terminada informa si amplió el último plano.
- **Silenciar / bloquear**: etiquetas y menú contextual explican que silenciar afecta a reproducción y exportación, mientras que bloquear protege los clips. Los ajustes y tooltips de clip muestran inicio/duración en frames y segundos; fades también muestran segundos. Una suelta inválida informa del rechazo.
- Durante una grabación se bloquean los cambios estructurales y la edición de clips. Notas, navegación y finalización siguen disponibles.
- Exportación conserva PDF y vídeo, con resumen contextual de paneles o duración/FPS/pistas activas.
- Acciones **Edit storyboard panel notes** y **Fit animatic timeline** añadidas al buscador y a Preferencias → Shortcuts, sin reasignar teclas existentes. Command Helper actualizado para notas, zoom, pistas y ripple trim.
- Corrección compartida: egui entrega Ctrl+rueda como zoom, no como desplazamiento normal. El gráfico de Property Curves también procesa ese evento, conservando el zoom exclusivo de valores con Ctrl.
- README y catálogos de idioma actualizados. Cadenas nuevas en español e inglés; fallback inglés explícito donde falta traducción.

## Cobertura de auditoría

| Hallazgo | Cobertura y límites |
|---|---|
| UX-34 / UX-40 | Jerarquía S/P y destino antes/después en planos. Reordenar escenas conserva su comportamiento existente; no se añade un nuevo navegador de escenas. |
| UX-41 | Ripple explícito, duración en segundos, zoom anclado, autodesplazamiento limitado a arrastres y trim fuera del área visible. |
| UX-42 | Editor completo independiente del ancho, resumen/clic en planos estrechos e inclusión en PDF. |
| UX-43 | Agrupación Audio, inicio/destino/nivel, estado al parar y resultado de extensión. Dispositivo predeterminado existente; no se añade selector de micrófono. |
| UX-44 | Unidades y semántica de mute/lock. Solo y mezcla avanzada por pista quedan pendientes. |
| UX-45 | Resumen diferenciado de PDF/vídeo. Preview de PDF, selector de rango y control de opacidad del borrador quedan pendientes. |
| UX-56 / UX-57 | Cadenas nuevas, acciones configurables y ayuda de los gestos modificados. |

## Verificación

- `cargo test --locked`: **629 aprobadas, 0 fallos, 73 ignoradas**, 7,88 s tras compilar. [Registro](evidence/TESTS.txt).
- Capturas headless con preferencias aisladas: **1 prueba aprobada**, cuatro vistas reales. [Registro](evidence/CAPTURES.txt).
- Clippy y presupuesto Windows: **sin avisos nuevos**, 311 preexistentes; no se modifica la baseline. [Resumen](evidence/CLIPPY.txt).
- `cargo fmt --all -- --check` y `git diff --check`: correctos.
- `cargo build --release --locked`: **correcto**. Actualizado `target/release/libretoon.exe`, que usa el lanzador habitual. [Registro](evidence/RELEASE.txt).

Las pruebas nuevas verifican inserción antes/después en ambos sentidos, cambio de escena sin perder identidad, zoom anclado y límites, notas sin modificar duración ni dibujos y con undo/guardado nativo, Ctrl+rueda real en timeline y curvas sin modificar claves, y ausencia de autodesplazamiento en una pulsación sin arrastre. La suite conserva las regresiones de audio entre pistas, trim, mezcla/exportación, storyboard, escenas, rendimiento del trabajo visible y recuperación. El caso de grabación existente comprueba también el mensaje de ampliación del último plano.

Se utilizan preferencias aisladas; estas pruebas no abren el micrófono físico. Se mantiene la implementación de captura en trabajador y sus límites existentes.

## Capturas revisadas

- [Storyboard y audio multipista](evidence/storyboard-audio.png).
- [Pantalla compacta](evidence/storyboard-compact.png).
- [Notas completas con zoom reducido](evidence/full-notes.png).
- [Tema claro](evidence/storyboard-light.png).
