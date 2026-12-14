# UI/UX — quinta tanda: inspectores y dibujo

Continuación de la [cuarta tanda](../UI_UX_FOURTH_BATCH_2026-12-13/README.md), según la [auditoría](../UI_UX_AUDIT_1.1.0_2026-12-13/INFORME.md). Estilo y versión 1.1.0 conservados. No cambia el esquema del documento nativo ni se publica nada.

## Cambios

- **Jerarquía del inspector**: encabezado único con icono y contexto. Ancho, opacidad aplicable, suavizado y estabilizador preceden las opciones plegables de tableta/pincel y apariencia del contorno. Nodos y Anchura presentan primero sus herramientas específicas. Espaciado de texto, perfiles secundarios, apariencia, alineación/orden y grupos/protección se pliegan; el nombre de fuente se adapta al ancho.
- **Dibujo nuevo frente a selección**: los controles de estilo de creación no editan un objeto que siga seleccionado. Se conserva la acción explícita Aplicar estilo a la selección. Los controles de edición de nodos siguen teniendo su ámbito propio.
- **Transparencia**: los pickers de la selección muestran su alfa real sin cambiar el dibujo al abrirse. Se conservan los valores opacos de creación al muestrear una selección, comportamiento ya cubierto por una regresión existente. La edición explícita de color, paletas/recientes y las rutas de dibujo vectorial guardan RGBA sin premultiplicar, evitando oscurecer colores transparentes por aplicar alfa dos veces. No se convierte ni modifica el color de dibujos ya guardados.
- **Valores mixtos**: avisos para rellenos, contornos, grosores y radios distintos. El inspector encuentra el primer relleno/contorno real aunque el primer elemento seleccionado no tenga ese canal.
- **Esquinas**: editar un radio no sustituye los otros tres de los demás rectángulos. Enlazar propaga la última esquina editada; inicialmente utiliza la superior izquierda. Se explican píxeles y ajuste proporcional de radios grandes. Hover/foco de un campo señala su esquina en el lienzo. Se conservan primitivas, contornos/rellenos asociados, transformaciones e historial.
- **Preview Delete**: vista opcional roja de los objetos o fragmentos seleccionados, sin materializarlos, modificar geometría ni crear undo. Comparte las referencias COW de geometría, limita la vista a 64 elementos y un presupuesto de 20 000 controles; símbolos, imágenes o geometría compleja se señalan por límites. No sustituye Delete ni añade una confirmación obligatoria.
- **Recorte**: modos con nombre y acción efectiva, incluido Alt temporal. Recortar trazo opera en capas visibles desbloqueadas; quitar relleno actúa en la capa activa y conserva contornos. Se mantienen los previews rojos existentes y se explica su diferencia con selección libre y combinación de formas.
- **Relleno vinculado**: inspección bajo demanda de referencias ausentes, ambiguas o modificadas, y resaltado de sus trazados de origen. Se conserva el vínculo/reparación existente y Mayús+Cubo. El informe no certifica el cierre de la región. No se ejecutan reconstrucciones del bote ni hash del proyecto al mover el cursor.
- **Nodos**: contador de trazados abiertos/cerrados, botones adaptados al ancho y explicaciones con minidiagramas de esquinas, suavidad, simetría y tangentes automáticas. Operaciones existentes de conexión, segmentos, apertura y borrado conservadas.
- **Cubo**: ámbito visible de fotograma actual, rango de claves o claves siguientes, capa y cantidad prevista. Conserva el preview, límites y resultados existentes de relleno multiframe.
- README y catálogos actualizados; español e inglés, con fallback inglés explícito donde aún falta traducción.

## Cobertura

| Hallazgo | Cobertura y límites |
|---|---|
| UX-20/21 | Contexto, orden y opciones secundarias; separación de estilo de creación y selección. |
| UX-23 | Ámbito de selección, protección frente a Merge y preview de borrado sin cambios en documento. |
| UX-24 | Fuentes e inspección de referencias con resaltado. No se añade reparación topológica automática ni se certifica una región cerrada. |
| UX-25 | Referencia visual de esquina, propagación explícita, unidades y preservación de radios no editados. |
| UX-27 | Nombres, ámbitos y previews de las operaciones existentes. No se añade una operación booleana nueva. |
| UX-29 | Contexto de trazado y diagramas de modos; sin sustituir el motor de nodos. |
| UX-31 | Ámbito y cantidad del cubo vectorial. No cambia el sistema general de multiframe. |
| UX-32 | Jerarquía, fuente adaptable y espaciado plegable en texto; valores mixtos de estilo. |

Rigging, luces/efectos, catálogo completo de atajos e iconografía global siguen reservados para las tandas siguientes.

## Verificación

- `cargo test --locked`: **640 aprobadas, 0 fallidas, 74 ignoradas** (8,29 s de ejecución). [Registro](evidence/TESTS.txt).
- Captura de la interfaz real con egui: **11 vistas**, prueba visual aprobada; preferencias aisladas. [Registro](evidence/CAPTURES.txt).
- Clippy y presupuesto Windows: **ninguna advertencia nueva**, 311 existentes. [Registro](evidence/CLIPPY.txt).
- `cargo fmt --all -- --check` y `git diff --check`: aprobados.
- `cargo build --release --locked`: aprobado; ejecutable `target/release/libretoon.exe` actualizado. [Registro](evidence/RELEASE.txt).

Las regresiones cubren alfa real del picker y valores opacos de creación, RGBA sin premultiplicar, aislamiento de los controles de creación, opacidad cero, radios individuales y undo, referencia visual de esquina sin cambios al documento, preview de fragmentos limitado a su selección/fotograma, diagnóstico de referencias vinculadas y estilos de selecciones mixtas sin alterar imágenes o símbolos. En texto, color y ancho de contorno mantienen sincronizados los metadatos editables.

Las capturas son de renderizado automatizado de la interfaz; no equivalen a una prueba física de tableta ni a ejecutar compilaciones de macOS/Linux.

## Capturas

- [Pincel: controles básicos](evidence/brush-basics.png)
- [Selección mixta](evidence/mixed-selection.png) · [Tema claro](evidence/mixed-light.png)
- [Esquinas](evidence/rectangle-corners.png) · [Referencia visual de esquina](evidence/corner-focus.png)
- [Vista previa de borrado](evidence/delete-preview.png)
- [Anchura](evidence/width-controls.png) · [Nodos](evidence/node-controls.png)
- [Recorte de relleno](evidence/fill-trim.png) · [Ámbito del cubo](evidence/bucket-scope.png)
- [Texto en ancho compacto](evidence/text-compact.png)
