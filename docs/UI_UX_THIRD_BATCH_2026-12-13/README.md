# UI/UX — tercera tanda: Property Curves

Continuación de la [segunda tanda](../UI_UX_SECOND_BATCH_2026-12-13/README.md), según la [auditoría](../UI_UX_AUDIT_1.1.0_2026-12-13/INFORME.md). Se mantiene el estilo y la versión 1.1.0.

## Cambios

- Entrada contextual a **Property Curves**, con pestañas **Timing / Values**. Timing modifica el progreso de una interpolación; Values modifica valores reales. Objetos, huesos, pins, cámaras, luces y efectos conservan sus modelos de animación y formato nativo.
- La ventana identifica el destino. Una selección vacía, múltiple, parcial o bloqueada muestra una explicación. Los destinos especializados indican qué selección o claves necesitan. Cambiar de pestaña cierra la vista anterior.
- El gráfico mantiene su encuadre mientras se edita: **Fit all**, **Fit selection**, zoom con botones o rueda anclado al cursor; Shift limita el zoom al tiempo y Ctrl a valores. Alt + arrastrar espacio vacío desplaza la vista. Regla temporal en fotogramas desde 1 y unidades de propiedades conocidas; parámetros FX sin unidad declarada conservan su valor nativo.
- Selección de claves con clic, Shift + clic o recuadro. Tiradores Bézier existentes, tangentes vinculadas y Alt para separarlas. Detalles numéricos plegables, con lista virtualizada.
- Con el gráfico enfocado: **Ctrl/Cmd+A, C, V**, **Suprimir/Retroceso**, **F** para encuadrar y **Esc** para quitar selección/foco. Los campos de texto conservan su foco propio.
- Pegar conserva los intervalos entre claves y comienza en el cabezal. Las colisiones se rechazan por defecto; **Replace existing keys** permite reemplazarlas explícitamente. Rechazos de movimiento, pegado y escalado temporal muestran el motivo, sin aplicar parcialmente la operación.
- Fondo, rejilla, claves, tiradores y texto usan el tema. Ventanas limitadas a la pantalla con desplazamiento vertical; no se restringen al pequeño rectángulo disponible del lienzo.
- Edición desactivada durante reproducción. No se modifican documentos al navegar, encuadrar o seleccionar claves. El render del canal utiliza 401 muestras y consulta binaria; no se recorre el proyecto. Las búsquedas de pertenencia de selecciones grandes usan conjuntos.
- README actualizado. Nuevas claves en todos los catálogos; español traducido y fallback inglés explícito donde falta traducción.

## Cobertura

| Hallazgo | Cobertura |
|---|---|
| UX-35 | Pestañas y distinción entre progreso y valores, con destinos contextuales. |
| UX-36 | Regla, unidades, zoom por eje, desplazamiento y encuadre. |
| UX-37 | Mensajes de rechazo, reemplazo explícito y foco de teclado. No se añade una previsualización independiente de la posición rechazada. |
| UX-38 | Colores de tema y capturas del gráfico real. |
| UX-39 | Estados vacíos y guía por destino. |
| UX-17 | Teclado del gráfico; no supone una reescritura de todos los contextos de teclado de la aplicación. |

## Verificación

- `cargo test --locked`: **624 aprobadas, 0 fallos, 72 ignoradas**, 8,06 s tras compilar. [Registro](evidence/TESTS.txt).
- Capturas headless con preferencias aisladas: **1 prueba aprobada**, cinco vistas reales. [Registro](evidence/CAPTURES.txt).
- Clippy y presupuesto Windows: **sin avisos nuevos**; permanecen 311 preexistentes y no se cambia la baseline. [Resumen](evidence/CLIPPY.txt).
- `cargo fmt --all -- --check` y `git diff --check`: correctos.
- `cargo build --release --locked`: **correcto**. Actualizado `target/release/libretoon.exe`, que usa el lanzador habitual. [Registro](evidence/RELEASE.txt).

Las pruebas nuevas verifican pegado atómico, reemplazo explícito, conservación de tangentes, colisiones y límites al mover claves, selección que cruza otras claves, zoom anclado, rangos extremos y operaciones de teclado limitadas al gráfico enfocado. Se mantienen las regresiones de animación, rigging, luces, efectos, historial, documentos y exportación.

## Capturas revisadas

- [Valores](evidence/values-1366.png).
- [Ventana compacta](evidence/values-compact.png).
- [Tema claro](evidence/values-light.png).
- [Selección vacía](evidence/empty-values.png).
- [Timing con interpolación](evidence/timing.png).

Esta tanda no completa los trabajos pendientes de storyboard/audio ni la revisión restante de inspectores e iconos de toda la auditoría.
