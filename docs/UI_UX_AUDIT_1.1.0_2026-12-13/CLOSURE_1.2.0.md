# Cierre de la auditoría UI/UX · LibreToon 1.2.0 UI Edition

14 de diciembre de 2026. La auditoría original es una fotografía de 1.1.0; sus informes históricos se conservan. La implementación se dividió finalmente en ocho tandas. Esta matriz enlaza el resultado funcional de los 60 hallazgos con los cambios entregados, sin presentar propuestas antiguas como errores actuales.

[Informe final y pruebas](../UI_UX_EIGHTH_BATCH_2026-12-14/README.md) · [Notas 1.2.0](../RELEASE_NOTES_1.2.0.md).

| Hallazgo | Tandas | Cierre funcional |
|---|---|---|
| UX-01 | 1, 8 | Paneles adaptables, barra compacta y color fijo; regresiones de viewport y redimensionado. |
| UX-02 | 1, 4 | Storyboard con acciones primarias compactas, opciones contextuales y timeline compartida. |
| UX-03 | 1, 4 | Controles secundarios plegados y más espacio útil para capas. |
| UX-04 | 8 | Rótulos de 10 unidades; hitboxes normales 32×30 y compactas 27×24, con scroll cuando falta altura. |
| UX-05 | 1, 7 | Pestañas de inspector estables y variante compacta con nombres accesibles. |
| UX-06 | 1, 8 | Paneles diferenciados por espacio de trabajo; Restablecer disposición recupera todos los contextos. |
| UX-07 | 7, 8 | Preferencias acotadas, catálogo virtualizado y navegación compacta. |
| UX-08 | 1, 7, 8 | Pruebas de tareas y capturas en tamaños de portátil y escala lógica simulada. |
| UX-09 | 1 | Guardado normal y Guardar como con modificadores exactos. |
| UX-10 | 1, 7 | Conflictos visibles; reemplazo explícito o cancelación. |
| UX-11 | 1, 7 | Archivo y exportación en registro editable compartido. |
| UX-12 | 7 | Grupos, nodos y navegación por escenas/planos en registro, buscador y menús. |
| UX-13 | 1, 7 | Ayudas derivadas de la asignación vigente; no se fija G para una acción reasignada. |
| UX-14 | 7, 8 | Disponibilidad y motivos de contexto, también sin selección/cámara/historial. |
| UX-15 | 1 | Animation Manager recupera el inspector oculto. |
| UX-16 | 1, 5, 7 | Helper pintado sobre el viewport, sin reservar espacio, con gestos y teclas pertinentes. |
| UX-17 | 3, 7, 8 | Foco de texto/gráfico y activación de botones por teclado comprobados. |
| UX-18 | 7, 8 | Familias, sin asignar/conflictos, búsqueda por combinación, perfiles y reservas. |
| UX-19 | 1, 5 | Apertura del picker conserva alfa; edición explícita guarda RGBA sin doble alfa. |
| UX-20 | 1, 5 | Contexto de herramienta/selección y aislamiento de estilo de creación. |
| UX-21 | 5 | Controles básicos de dibujo antes de presión, perfiles y opciones secundarias. |
| UX-22 | 2 | Modo Object/Merge visible; no convierte dibujos existentes al cambiarlo. |
| UX-23 | 2, 5 | Ámbito completo/fragmentos y preview de Delete sin mutar el documento. |
| UX-24 | 2, 5 | Vínculo visible, diagnóstico bajo demanda y trazados de origen resaltados; reparación existente conservada. |
| UX-25 | 5 | Radios mixtos, edición individual, vínculo explícito y referencia de esquina en lienzo. |
| UX-26 | 2 | Grosor del anillo con unidad y explicación; radio interior nativo conservado. |
| UX-27 | 5 | Recorte de trazo/región con ámbitos y previews reales; no se anuncia una booleana inexistente. |
| UX-28 | 2 | Objetivo de máscara, regreso y reemplazo de dibujo explícitos. |
| UX-29 | 5, 7 | Nodos con diagramas de modos, contexto de trazado y comandos asignables. |
| UX-30 | 2 | Recientes compartidos separados de favoritos y vinculados. |
| UX-31 | 5 | Cubo muestra capa, rango y cantidad de claves afectados. |
| UX-32 | 5 | Tipografía y nombres adaptables; estilos mixtos y opciones plegables. |
| UX-33 | 4, 7 | Jerarquía de reproducción y edición de frames; AutoKey distinguible de grabación. |
| UX-34 | 4, 7 | Escena/plano/clip con jerarquía e iconos diferenciados. |
| UX-35 | 3 | Timing/Values y destino explícito. |
| UX-36 | 3 | Regla, unidades, zoom por eje, pan y encuadre del gráfico. |
| UX-37 | 3 | Rechazos atómicos con motivo; reemplazo de claves explícito. |
| UX-38 | 3, 8 | Gráfico usa el tema; contraste numérico de textos y capturas claro/oscuro. |
| UX-39 | 3 | Estados vacíos y guía de selección/destino. |
| UX-40 | 4 | Marcos de escena, jerarquía y destino de inserción al arrastrar. |
| UX-41 | 4 | Ripple, duración resultante, zoom y autodesplazamiento en arrastre. |
| UX-42 | 4 | Editor completo de notas independiente del ancho de plano. |
| UX-43 | 4 | Audio agrupado, grabación con estado/tiempo/destino y extensión de toma explícita. |
| UX-44 | 4, 8 | Frames/segundos, mute, solo y bloqueo con política común de reproducción/exportación. |
| UX-45 | 4, 8 | Rango de PDF, preview de primera página, notas y opacidad de borrador de solo visor. |
| UX-46 | 6 | Recorrido de rig y hueso/padre/piezas seleccionados. |
| UX-47 | 6 | Estructura/pesos/pose/prueba diferenciadas, con semántica de claves y controles plegables. |
| UX-48 | 6 | Luces básicas/avanzadas, receptores y claves claros. |
| UX-49 | 6, 7 | Visor frente a salida, restauración de preview y orden numerado de FX. |
| UX-50 | 2, 8 | Búsqueda, tipo y análisis de referencias cancelable en trabajador; filtros de uso sin escaneo por tecla. |
| UX-51 | 8 | Miniaturas con estado y ejemplos con descripción del aprendizaje. |
| UX-52 | 6, 8 | Ventanas movibles/plegables/acotadas y recuperación; el foco conserva sus gestos de cancelación. |
| UX-53 | 1, 8 | Errores de archivo repetibles/persistentes, éxitos breves y último mensaje consultable. |
| UX-54 | 1, 8 | Resultados persistentes con destino/abrir/copiar y cancelación de exportación; PDF revisable. |
| UX-55 | 1 | FPS correcto y preparación de FFmpeg guiada con avanzados plegables. |
| UX-56 | 3–8 | Textos nuevos ES/EN y fallback explícito; nombres del usuario se conservan. |
| UX-57 | 7, 8 | Roles/nombres/estado de botones gráficos, foco visible, ayuda al foco y rutas de menú. |
| UX-58 | 6–8 | Estado comunicado también por nombres/modos; temas comprobados y contraste principal/secundario. |
| UX-59 | 5–8 | Unidades, capitalización y glosario de controles modificados; no se traducen nombres del usuario. |
| UX-60 | 1, 4, 8 | Trabajos con ámbito/estado/resultado, cancelación de exportación y análisis de recursos; previews fuera de UI. |

## Qué significa el cierre

Las mejoras funcionales de la auditoría quedan integradas en esta entrega; no hay una novena tanda de implementación reservada. Se mantiene la identidad visual y las operaciones de dibujo existentes. Los diagnósticos de vínculos no se presentan como una reparación topológica nueva, ni el recorte como una operación booleana que no existe. Los perfiles no sobrescriben silenciosamente asignaciones en conflicto.

La cobertura automatizada incluye regresiones de edición, historial, documentos, curvas, rigging, luces, audio y exportación, tareas de layout y capturas de la interfaz real. El informe final distingue ejecución de pruebas, renderizado de capturas y compilación release.

Las mediciones de contraste se limitan a textos principales/secundarios sobre panel. Las capturas a escala lógica no certifican el escalado físico de monitores. El uso con lectores de pantalla, hardware de tableta/touchpad y macOS/Linux necesita esos entornos: no se afirma una certificación universal ni ausencia absoluta de bugs. Son límites de validación, no funcionalidades prometidas y dejadas sin código.

## Informes por tanda

- [1 · Prioridades iniciales](../UI_UX_IMPLEMENTATION_2026-12-13/README.md)
- [2 · Dibujo, recursos y contexto](../UI_UX_SECOND_BATCH_2026-12-13/README.md)
- [3 · Property Curves](../UI_UX_THIRD_BATCH_2026-12-13/README.md)
- [4 · Storyboard y montaje](../UI_UX_FOURTH_BATCH_2026-12-13/README.md)
- [5 · Inspectores y dibujo](../UI_UX_FIFTH_BATCH_2026-12-14/README.md)
- [6 · Rigging, luces y efectos](../UI_UX_SIXTH_BATCH_2026-12-14/README.md)
- [7 · Atajos, preferencias e iconos](../UI_UX_SEVENTH_BATCH_2026-12-14/README.md)
- [8 · Cierre y 1.2.0](../UI_UX_EIGHTH_BATCH_2026-12-14/README.md)
