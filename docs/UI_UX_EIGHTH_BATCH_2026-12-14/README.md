# UI/UX · octava tanda y cierre · 1.2.0 UI Edition

Cierre de las ocho tandas de la [auditoría](../UI_UX_AUDIT_1.1.0_2026-12-13/INFORME.md), conservando el estilo actual. [Matriz de los 60 hallazgos](../UI_UX_AUDIT_1.1.0_2026-12-13/CLOSURE_1.2.0.md).

## Cambios finales

- **1.2.0 · UI Edition** en Cargo, lockfile, título nativo, cabecera y créditos. El recurso de versión Windows usa la versión de Cargo. README y notas de versión actualizados; no se publica nada.
- **Disposiciones por espacio de trabajo** para los paneles de Animación/Storyboard/Rigging. Se preserva la navegación y se recuperan todos los tamaños con Restablecer disposición. No se envuelven los paneles en un contenedor que consuma el espacio del lienzo.
- **Barra de herramientas**: rótulos de 10 unidades, botones habituales de 32×30 en la barra normal y formato compacto de 27×24 cuando falta altura o se solicita en preferencias. Controles de color fijados al pie, independientes del scroll de herramientas.
- **Acceso por teclado y nombres**: ayuda al foco, contorno visible, estado seleccionado y habilitado correctos para los botones gráficos compartidos. Los controles de audio exponen nombres y estados. Se preserva la activación nativa por Enter/Espacio y el foco de texto.
- **Mensajes**: los errores repetidos de apertura/guardado pueden volver a mostrarse; los mensajes breves de éxito caducan y permanecen consultables. Resultados de exportación mantienen ruta, apertura y detalles persistentes.
- **Home**: estados de miniatura en preparación/en cola/no disponible y descripción de aprendizaje de los ejemplos, sin atribuir un fallo de generación a la ausencia de textura en una captura.
- **Biblioteca**: análisis explícito de referencias en segundo plano, cancelable, con filtros Referenciados/Sin referencias. Recorre celdas compartidas una vez por análisis; nunca al escribir cada letra. El índice retiene una instantánea COW para detectar cambios sin comparar toda la geometría. No instala resultados parciales ni borra recursos automáticamente. Las referencias dentro de símbolos también cuentan.
- **PDF de storyboard**: diálogo con rango de planos, preview de la primera página real y elección de destino al exportar. Usa el mismo maquetador, notas, fuentes y fotograma de origen que el PDF. La preview se calcula fuera de la interfaz, tiene una sola tarea por diálogo y no crea un archivo final. Cancelar el diálogo de destino conserva los ajustes.
- **Opacidad del borrador**: preferencias y menú del botón de borrador, con persistencia del ajuste. Multiplica únicamente el pintado del overlay, incluidos gradientes e imágenes; no modifica dibujo, duración ni exportación.
- **Solo de audio**: control S y alternativa contextual; el silencio tiene prioridad. Política única para preview nativo, preparación de audio y exportación. Campo nativo compatible con documentos anteriores, claves/recursos compartidos y undo conservados. Se mantiene la mezcla y fundidos por clip existentes.
- **Ventanas flotantes y contraste**: referencias plegables y ventanas limitadas al espacio disponible, recuperación global conservada. Texto de recursos usa el tema. Prueba numérica de contraste para texto principal/secundario sobre panel en los 14 temas; no equivale a certificar toda la aplicación.
- **Comandos**: razones claras para deshacer/rehacer vacíos, orden sin selección, claves sin cámara y capas no editables. La ruta de atajos evita consultar disponibilidad si no hay eventos de tecla.

## Compatibilidad y alcance

Se mantiene la geometría, los datos COW y el historial de los flujos existentes. No cambia el esquema base del proyecto; solo se añade un campo de solo opcional, con valor falso por defecto. Los límites de FLA/SVG se conservan. Los controles de vista no se exportan como dibujo.

El cierre cubre las mejoras funcionales de la auditoría. La validación física con distintos touchpads/tabletas, lectores de pantalla y compilaciones de otros sistemas requiere esos entornos; no se presenta la automatización de Windows como certificación de hardware o accesibilidad completa.

## Verificación

- `cargo fmt --all -- --check` y `git diff --check`: correctos.
- Suite completa: **661 aprobadas, 0 fallos, 78 ignoradas**, 18,01 s. [Registro](evidence/TESTS.txt).
- Clippy para todos los targets: **0 avisos nuevos**, 311 existentes dentro del presupuesto. [Registro](evidence/CLIPPY.txt).
- Empaquetado Python: **37 pruebas aprobadas**. [Registro](evidence/PACKAGING.txt).
- Captura automatizada real de egui: **7 vistas**, prueba aprobada; revisadas visualmente, incluyendo interfaz compacta, tema claro, biblioteca, preferencias, audio y PDF. [Registro](evidence/CAPTURES.txt).
- Preview de PDF renderizada por el mismo maquetador de exportación, con rango y notas comprobados: [primera página](evidence/pdf-first-page.png).
- Compilación release de Windows: **correcta**, 2 min 19 s. Ejecutable actualizado en `target/release/libretoon.exe`; recursos FileVersion y ProductVersion verificados como **1.2.0**. [Registro](evidence/RELEASE.txt).

Las pruebas ignoradas no forman parte del total aprobado; la prueba de capturas se ejecutó explícitamente. No se han ejecutado builds de macOS/Linux ni pruebas físicas de tabletas/lectores de pantalla en esta sesión.
