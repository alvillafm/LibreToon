# UI/UX — segunda tanda

Continuación de la [primera tanda](../UI_UX_IMPLEMENTATION_2026-12-13/README.md), basada en la [auditoría](../UI_UX_AUDIT_1.1.0_2026-12-13/INFORME.md). Se mantiene el estilo y la versión 1.1.0.

## Cambios

- **Colores recientes** en Color, antes de la paleta principal. Historial compartido entre capas y documentos, con un máximo de 32 colores sin duplicados. Conserva la opacidad. Favoritos y colores vinculados mantienen su función independiente.
- Las elecciones del selector se consolidan al soltar el ratón o salir de la edición de texto; no se añade cada posición intermedia de un arrastre. El historial se guarda en preferencias, sin modificar proyectos ni crear pasos de undo.
- **Biblioteca con búsqueda por palabras y filtro de tipo**: símbolos, imágenes, vídeo o audio. Encuentra recursos dentro de carpetas cerradas. Borrar filtros recupera la navegación habitual.
- Mientras hay filtros se desactiva la reorganización de carpetas mediante arrastre para evitar movimientos basados en una jerarquía oculta. Se conserva el arrastre de recursos al lienzo. Abrir una carpeta encontrada limpia el filtro y la despliega.
- Los recursos multimedia usan los iconos vectoriales de LibreToon, sustituyendo glifos dependientes de la fuente.
- **Modo Object/Merge visible en la cabecera del viewport**, también al ocultar el inspector o usar Selección. Su menú explica que afecta al dibujo nuevo. El inspector explica separación/protección y recorte destructivo; cambiar el modo no convierte dibujos existentes.
- **Selección completa frente a fragmentos**: ayudas junto al contexto del inspector explican qué herramienta usar.
- **Máscaras**: aviso de edición, regreso al dibujo junto al aviso (también en pantalla compacta), nombre del dibujo afectado y capa de origen. La acción que vacía el dibujo se llama **Replace mask drawing**, conservando su undo y los accesos para editar con nodos/pluma y regresar al dibujo.
- **Relleno vinculado**: el inspector indica el vínculo al seleccionar rellenos asociados al contorno. Conserva la acción de revinculación existente; no se altera su algoritmo ni se certifica automáticamente la salud de todos los contornos.
- **Ring thickness** controla el grosor como porcentaje del radio exterior: subirlo engrosa la pared y 100 % produce un óvalo sólido. El formato nativo y el cálculo de curvas siguen usando el radio interior existente.
- **Iconos diferenciados** para Mirror/Symmetry, Bones/IK, Weight Paint/Auto Weights y cuentagotas/pincel. Se conserva retícula, grosor de línea y color activo.
- README actualizado. Cadenas nuevas en español e inglés; otros idiomas conservan fallback explícito en inglés.

## Cobertura de auditoría

| Hallazgo | Cobertura |
|---|---|
| UX-22 | Indicador global, explicación y cambio de modo sin conversión de dibujos existentes. |
| UX-23 | Ayuda de selección completa/fragmentos; no se sustituye el sistema de selección ni se añade preview de borrado. |
| UX-24 | Estado de vínculo en rellenos seleccionados; reparación existente conservada. Diagnósticos visuales avanzados pendientes. |
| UX-26 | Control de grosor del anillo y explicación de unidades. |
| UX-28 | Contexto de máscara y reemplazo explícito. |
| UX-30 | Historial de recientes separado de favoritos y vinculados. |
| UX-50 | Búsqueda y filtros de tipo; el filtro por uso/recursos sin usar queda pendiente para evitar escanear todo el proyecto en cada pulsación. |
| Iconografía | Diferenciación de las familias indicadas y eliminación de glifos multimedia; no se redibujan las 141 variantes. |

## Verificación

- `cargo test --locked`: **620 aprobadas, 0 fallos, 71 marcadas como ignoradas**, 13,74 s tras compilar. [Registro](evidence/TESTS.txt).
- Generador de capturas: **1 prueba aprobada**, seis vistas del editor y un atlas. [Registro](evidence/CAPTURES.txt).
- Clippy y presupuesto de avisos de Windows: **sin avisos nuevos**; permanecen 311 preexistentes y no se modifica la baseline. [Resumen](evidence/CLIPPY.txt).
- `cargo fmt --all -- --check` y `git diff --check`: correctos.
- `cargo build --release --locked`: **correcto**, 2 min 30 s. Actualizado `target/release/libretoon.exe`, que usa el lanzador habitual. [Registro](evidence/RELEASE.txt).

Las pruebas nuevas verifican historial acotado y sin duplicados, opacidad y persistencia de preferencias, continuidad entre documentos, consolidación de un arrastre del selector, búsqueda dentro de carpetas cerradas y filtro de tipo, prevención de movimientos internos bajo filtros, geometría diferente para conceptos diferentes y cambio de modo sin modificar el dibujo ni crear pasos de undo. Se mantienen las regresiones de dibujo, guardado, máscaras, óvalos, timeline y layout de la suite completa.

## Capturas

- [Recientes](evidence/recent-colors.png).
- [Búsqueda en biblioteca](evidence/library-filter.png).
- [Modo Merge](evidence/merge-mode.png).
- [Grosor del anillo](evidence/ring-thickness.png).
- [Contexto de máscara](evidence/mask-context.png) y [vista compacta con regreso accesible](evidence/mask-compact.png).
- [Iconos diferenciados, normales y activos](evidence/icon-variants.png).

Son capturas del editor real renderizado sin ventana nativa, no prototipos. La vista compacta usa dimensiones lógicas equivalentes al 150 %; no certifica el escalado físico de Windows. No se afirma validación física con tableta/touchpad ni en macOS/Linux. La identificación de estados de relleno vinculados es informativa y no sustituye una comprobación geométrica de todos sus contornos.
