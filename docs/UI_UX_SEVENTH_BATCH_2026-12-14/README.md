# UI/UX · séptima tanda: atajos, preferencias e iconos

Continuación de la [sexta tanda](../UI_UX_SIXTH_BATCH_2026-12-14/README.md), según la [auditoría](../UI_UX_AUDIT_1.1.0_2026-12-13/INFORME.md). Estilo actual y versión 1.1.0 Storyboard Edition conservados. No se publica nada ni cambia el documento nativo.

## Comandos y ámbito

- El registro crece de 53 a **71 acciones**, añadiendo al final, sin desplazar los índices guardados de preferencias anteriores. Las 36 herramientas conservan su registro; Airbrush sigue siendo una entrada heredada oculta en el catálogo, preservada en los perfiles.
- **Agrupar/desagrupar localmente** sin símbolos de biblioteca. Misma operación para inspector, menú, buscador y teclado; mantiene selección, geometría e historial. Se conserva la selección al proteger frente a Merge.
- **Nodos**: esquina, suave, simétrico, automático, conectar/fusionar extremos, abrir/dividir, segmento recto/curvo, simplificar y separar relleno/contorno son acciones asignables. Reutilizan los algoritmos existentes y sus comprobaciones. Los parámetros numéricos de transformación siguen en el inspector.
- **Navegación** por escena anterior/siguiente y plano anterior/siguiente, respetando la duración de cada plano. No añade pasos de undo al navegar. No se permite durante reproducción o grabación cuando ese cambio interferiría con la tarea.
- **Restaurar preview completo** incorporado al registro. Los comandos de visibilidad global se denominan explícitamente como ajustes del visor.
- Tools incluye menús de comandos de dibujo y de navegación con el atajo actual o la razón de no disponibilidad. Los grupos y nodos usan ayudas con la combinación configurada; el helper incluye los comandos asignados pertinentes. Se conserva el overlay sin reservar espacio.
- Valores predeterminados para perfiles nuevos/restablecidos: **Ctrl/Cmd+G** agrupar, **Ctrl/Cmd+Shift+G** desagrupar; **F6** clave, **F7** clave vacía, **F5** ampliar exposición, **Shift+F5** reducir y **Shift+F6** eliminar clave. G solo continúa siendo Selección de objeto. Las asignaciones existentes y sus vacíos deliberados no se sobrescriben.
- Se conserva el foco de texto y los gestos de contexto. Se amplía la referencia fija del gráfico con teclas de selección, copia/pegado, borrado, encuadre y navegación. Las teclas reservadas se distinguen de los comandos globales editables.

## Preferencias

- Búsqueda por comando, combinación o familia. Filtros de **familia**, **sin asignar** y **conflictos**, combinables, con cantidad y estado vacío claros. Conflictos identificados por texto y color, además del diálogo previo a reemplazar una asignación.
- Lista virtualizada, filas con nombre y familia, botones de 30 unidades y truncado con nombre completo al hover. Búsqueda, filtros y acciones permanecen fuera del desplazamiento de la lista.
- Ventana acotada al espacio disponible, navegación compacta con nombres en tooltip y encabezado del contenido. Se retira la altura mínima artificial de 560 unidades de la columna lateral. Comprobada visualmente en 700×600 y en tema claro.
- **Importar/exportar perfiles de atajos** con formato JSON versión 1 e identidades de herramienta/acción. Solo incluye combinaciones; no rutas, preferencias de guardado, paletas ni otros ajustes.
- Importación limitada a 256 KiB, validada antes de ofrecer **Aplicar atajos importados**. Rechaza versiones desconocidas, identidades repetidas, teclas desconocidas/reservadas y colisiones, sin cambios parciales. Un perfil parcial conserva las entradas no incluidas; volver a validar al aplicar evita introducir conflictos creados después de abrirlo.
- Restablecer explica que afecta a todos los atajos, incluidos los personalizados, y conserva las demás preferencias. No altera documentos ni geometría.

## Iconos

Lenguaje lineal y azul activo conservados. Nuevas identidades para panel de propiedades, ocultar panel, escenas, clips de animación, recorte vectorial, PDF, hoja de exposición, teclado y rendimiento. Se revisan Anchura, Puppet y Personaje para representar grosor, pins y una cara. Se conservan las familias diferenciadas de la segunda tanda y los recursos multimedia vectoriales.

Los usos principales se actualizan en rail, pestañas, escenas, exportación y registro de comandos. No se sustituye el icono genérico de película donde sigue representando vídeo. [Atlas de los 12 iconos](evidence/changed-icons.png).

## Cobertura

| Hallazgo | Cobertura |
|---|---|
| UX-07 | Dimensiones de preferencias y catálogo sin scroll anidado permanente. |
| UX-11/12 | Registro ampliado con grupos, operaciones de nodos, navegación y restauración del visor. |
| UX-13/14/16 | Combinaciones dinámicas, razones de contexto y helper con acciones relevantes. |
| UX-17 | Foco de texto conservado; se mantienen teclado y referencia de curvas. |
| UX-18 | Familia/sin asignar/conflictos, búsqueda por combinación, perfiles y alcance de Reset/reservas. |
| Iconografía | Familias semánticas restantes citadas arriba y usos principales. No se redibujan iconos cuyo significado era correcto. |

La revisión transversal de accesibilidad y estados restantes corresponde a la tanda de cierre; esta tanda no declara terminada toda la auditoría ni certifica uso físico con lector de pantalla o tableta.

## Verificación

- `cargo test --locked`: **651 aprobadas, 0 fallidas, 77 ignoradas**, 7,50 s de ejecución. [Registro](evidence/TESTS.txt).
- Capturas reales de egui: **2 pruebas aprobadas**, siete vistas y un atlas de 12 iconos, con preferencias aisladas. [Registro](evidence/CAPTURES.txt).
- Clippy y presupuesto Windows: **ninguna advertencia nueva**, 310 existentes; baseline conservada. [Registro](evidence/CLIPPY.txt).
- `cargo fmt --all -- --check` y `git diff --check`: aprobados.
- `cargo build --release --locked`: **aprobado**, 1 min 23 s. Actualizado `target/release/libretoon.exe`, que utilizan los lanzadores habituales. [Registro](evidence/RELEASE.txt).

Las regresiones comprueban perfiles válidos/parciales e importaciones inválidas o con conflictos, conservación de entradas no incluidas, índices heredados, ausencia de colisiones en los valores por defecto, agrupación por el evento real Ctrl/Cmd+G, conservación de selección/geometría y undo, foco de texto con una selección agrupable, navegación por duraciones y ausencia de pasos de undo al navegar. La suite vuelve a comprobar Deshacer/Rehacer de nodos de pluma en curso y operaciones de dibujo, guardado, rigging, luces, timeline y exportación. La regresión de geometría de iconos compara también las nuevas familias ambiguas.

## Evidencias

- [Catálogo completo](evidence/shortcuts-all.png) · [Nodos sin asignar](evidence/shortcuts-nodes.png)
- [Búsqueda por combinación](evidence/shortcuts-search.png) · [Conflictos](evidence/shortcuts-conflict.png)
- [Preferencias a 700×600](evidence/preferences-compact.png) · [Tema claro](evidence/shortcuts-light.png)
- [Recorte e iconos en contexto](evidence/drawing-icons.png) · [Atlas](evidence/changed-icons.png)
- [Inventario de herramientas, acciones y teclas predeterminadas](evidence/COMMANDS.tsv)

Son capturas automatizadas de la interfaz, no prototipos. No se han ejecutado builds de macOS/Linux ni pruebas físicas con tableta o lector de pantalla en esta tanda.
