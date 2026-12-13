# UI/UX — primera tanda de implementación

Continuación: [segunda tanda — dibujo, color, biblioteca e iconos](../UI_UX_SECOND_BATCH_2026-12-13/README.md).

Implementación basada en la [auditoría del 13 de diciembre](../UI_UX_AUDIT_1.1.0_2026-12-13/INFORME.md). Se conserva el estilo actual y la versión 1.1.0. No se han cambiado formatos de proyecto ni publicado cambios.

## Cambios

- Layout adaptable: anchura inicial del inspector según espacio disponible; pestañas compactas en una sola fila; timeline con altura acotada para conservar espacio de dibujo incluso al reducir la ventana.
- En ventanas compactas las herramientas secundarias del timeline se agrupan en **Timeline tools**. Los controles que no caben tienen desplazamiento horizontal, sin generar más bandas.
- Storyboard mantiene reproducción/grabación al principio, agrupa exportación/audio cuando falta espacio y permite desplazar horizontalmente los controles de escena/panel.
- **View → Reset workspace layout** recupera los tamaños de paneles y encuadra el lienzo. **View → Last message** recupera el último aviso.
- Inspector con encabezado de contexto (ajustes de herramienta/objetos seleccionados) y transformaciones antes de opciones secundarias al seleccionar.
- Abrir el selector de relleno o contorno ya no fuerza opacidad.
- **Animation Manager** vuelve a mostrar el inspector si estaba oculto.
- Conflictos de atajos explícitos: **Replace shortcut** o cancelar; no se elimina una asignación al detectar el conflicto.
- Nuevo/Abrir/Guardar/Guardar como/Exportar vídeo/Cerrar proyecto son acciones del registro compartido, buscables y personalizables. Modificadores exactos: Ctrl/Cmd+S y Ctrl/Cmd+Shift+S son comandos distintos.
- Teclas iniciales: Ctrl/Cmd+N, O, S, Shift+S, Shift+E y W. La migración preserva combinaciones ya ocupadas y las desasignaciones posteriores.
- Tooltips de herramientas y guardado/panel muestran la combinación configurada.
- Búsqueda de comandos con selección por flechas, Enter y explicación de algunas acciones fuera de contexto (storyboard, exportación en curso, edición de frames).
- Avisos consultables y copiables hasta cerrarlos; resultados de exportación persistentes, con destino, copiar ruta/detalles y abrir archivo/carpeta. Un fallo idéntico vuelve a comunicarse.
- Progreso de exportación muestra destino, tiempo transcurrido y estado de cancelación/finalización. Las secuencias no ofrecen abrir como archivo un nombre que no existe; los lotes conservan la lista de destinos.
- Corrección de FPS en inglés y colores de gráfico adaptados al tema; nuevas cadenas de esta tanda en español/inglés. Otros idiomas conservan fallback explícito en inglés para las cadenas nuevas.

## Relación con la auditoría

| Hallazgos | Estado de esta tanda |
|---|---|
| UX-01/02 | Layout compacto implementado; comprobar con capturas y tareas reales. No sustituye una sesión física de touchpad/tableta. |
| UX-09/10/15/19 | Correcciones de comportamiento y regresiones dirigidas. |
| UX-20 | Contexto de inspector y prioridad de transformación implementados; no se reordena todavía cada inspector especializado. |
| UX-53/54 | Avisos y resultado/destino persistentes implementados. El progreso combina render y escritura; no se presenta telemetría exacta de cada fase interna del códec. |
| UX-03/05/06/11/13/14/38/55/56 | Mejoras relacionadas incluidas; cobertura parcial donde el hallazgo propone cambios más amplios. |
| Resto de P2/P3 | Pendiente: no se presenta esta tanda como cierre de los 60 hallazgos. |

## Qué queda para próximas tandas

Iconografía semántica, recientes de color, biblioteca con filtros, jerarquía completa de inspector por herramienta, modos/selección/máscara más explicativos, navegación avanzada de curvas, mejoras de anotaciones/audio y validación de accesibilidad con hardware real. El catálogo de acciones tampoco cubre aún todas las operaciones de nodos y grupos.

## Verificación

- `cargo test --locked`: **615 aprobadas, 0 fallos, 70 ignoradas** (regresiones manuales/benchmarks), 8,71 s tras compilar. [Registro completo](evidence/TESTS.txt).
- Captura reproducible: `cargo test --locked priority_ux_visual_qa -- --ignored --nocapture --test-threads=1`: **1 aprobada**, siete capturas. [Registro](evidence/CAPTURES.txt).
- `cargo clippy --locked --all-targets` y control del presupuesto de Windows: **sin avisos nuevos**; permanecen 311 avisos preexistentes. No se amplió la baseline. [Resumen](evidence/CLIPPY.txt).
- `cargo fmt --all -- --check` y `git diff --check`: correctos.
- `cargo build --release --locked`: **correcto**, 1 min 34 s. Ejecutable actualizado en `target/release/libretoon.exe`, que usa `Abrir-LibreToon.cmd`. [Registro](evidence/RELEASE.txt).

La prueba de layout comprueba espacio útil, ausencia de mutaciones del documento y que Play quede visible fuera del lienzo. También se mantienen las regresiones de scroll con regla fija y de redimensionado por arrastre. Hay pruebas específicas de conflicto/reemplazo de atajos, migración y modificadores exactos, navegación del buscador, alfa del picker, panel oculto, restablecer layout y repetición de errores de exportación.

### Medidas comparables antes/después

Viewport completo, incluida la zona gris; proyecto de ejemplo y disposición inicial con inspector visible. Dimensiones lógicas redondeadas.

| Entorno | Antes | Después |
|---|---:|---:|
| Animación 1366×768 al 100 % | 920×322 | 942×362 |
| Animación 1366×768 al 150 % | 464×118 | 590×213 |
| Storyboard 1366×768 al 100 % | 920×222 | 942×282 |
| Storyboard 1280×720 al 150 % | 407×82 | 532×184 |

### Capturas

- [Animación](evidence/animation-1366.png), [animación compacta](evidence/animation-1366-150.png).
- [Storyboard](evidence/storyboard-1366.png), [storyboard compacto](evidence/storyboard-1280-150.png).
- [Contexto de selección](evidence/selection-context.png).
- [Resultado de exportación](evidence/export-result.png), [error persistente](evidence/export-error.png).

Son capturas del editor real renderizado sin ventana nativa, no prototipos. Las reducidas representan tamaños lógicos equivalentes al escalado; no son una prueba física del escalado de Windows. Los diálogos de resultado usan datos de ejemplo para revisar su maquetación: no se creó el archivo ficticio que aparece en esas capturas. El botón Abrir archivo solo se habilita si el archivo existe.

No se han probado físicamente tableta, micrófono, touchpad, lector de pantalla ni macOS/Linux en esta tanda. Los otros idiomas usan fallback explícito para las cadenas nuevas. La instrumentación de progreso distingue estado y destino; no mide por separado las fases internas solapadas de render/códec.
