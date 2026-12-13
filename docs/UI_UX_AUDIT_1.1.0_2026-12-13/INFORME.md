# Auditoría UI/UX de LibreToon 1.1.0 — Storyboard Edition

Estado posterior: [primera tanda implementada](../UI_UX_IMPLEMENTATION_2026-12-13/README.md) y [segunda tanda](../UI_UX_SECOND_BATCH_2026-12-13/README.md). Los hallazgos de este informe describen la base auditada; las tandas registran las correcciones y lo pendiente.

13 de diciembre de 2026 · Código de referencia: `bdf46ca` · Auditoría, sin cambios de comportamiento en la aplicación.

## Dictamen

**Conservaría el estilo actual.** LibreToon tiene una base coherente: iconos propios, contornos finos, selección azul y una distribución reconocible. El problema principal es la organización: demasiados controles compiten por espacio y algunas funciones requieren saber de antemano dónde buscarlas.

Las prioridades son **adaptación a portátiles y escalado, coherencia de comandos, feedback de errores, claridad entre herramienta y selección y separación de modos de edición**. Cambiar colores o sustituir todos los iconos aportaría menos.

Además de recomendaciones hay rutas de código problemáticas: guardar admite modificadores adicionales; reasignar una tecla borra silenciosamente otra; Animation Manager no recupera el inspector oculto; abrir un selector de color fuerza opacidad en una ruta del inspector. Se documentan para corregirlas y verificarlas, no se presentan como arregladas.

## Método y límites

- Revisión transversal de menús, herramientas, inspector, timeline, escenas, storyboard, audio, curvas, rigging, personajes, biblioteca, color, efectos, cámaras, exportación, preferencias y ayuda.
- **141 variantes gráficas** del sistema Icon renderizadas y revisadas, además de usos y glifos externos.
- Inventario ejecutado de **36 herramientas y 44 acciones** configurables internamente. Airbrush es una entrada heredada oculta en preferencias.
- **22 capturas del editor y un atlas**, con egui y el rasterizador real del proyecto: seis categorías de preferencias, tema claro/oscuro y ventanas reducidas. Veinte frames por captura para estabilizar ventanas.
- Simulaciones al 150 % usan dimensiones lógicas equivalentes: esos PNG no son capturas nativas del escritorio físico.
- Prueba de captura: `cargo test --locked ui_ux_audit_evidence -- --ignored --nocapture --test-threads=1`: **1 aprobada, 675 filtradas**, 68,03 s tras compilar. No equivale a ejecutar toda la suite ni a probar con usuarios.
- `object-curves*.png` **no muestra la ventana de curvas**: la selección del fixture no quedó válida. `node.png` muestra la herramienta sin nodos seleccionados. Para esos contenidos se usa revisión de código. No se atribuye al programa el fallo del fixture.
- No se probaron físicamente tableta/touchpad, lector de pantalla ni macOS; tampoco exportaciones finales o latencia. No se certifica accesibilidad ni ausencia de bugs. Las propuestas necesitan validación humana.

Evidencia: [capturas](evidence/), [atlas](evidence/all-icons.png), [141 revisiones](ICON_REVIEW.md), [usos de iconos](ICON_USAGE.csv), [superficies](UI_SURFACES.json), [registro](evidence/CAPTURE_LOG.txt), [harness](evidence/CAPTURE_HARNESS.rs.txt).

**P1:** puede impedir trabajar cómodamente o producir resultados inesperados. **P2:** fricción frecuente o poca descubribilidad. **P3:** refinamiento. **V:** observado visualmente; **C:** ruta comprobada en código; **R:** recomendación/hipótesis. No se identificó un P0 de pérdida irreversible de documentos.

## 1. Espacio, tamaños y jerarquía

El viewport incluye el área gris alrededor del dibujo; la superficie blanca útil puede ser menor.

| Entorno | Viewport, unidades lógicas | Área de ventana |
|---|---:|---:|
| 1600×1000, 100 % | 1154×554 | 40,0 % |
| 1366×768, 100 % | 920×322 | 28,2 % |
| 1280×720, 100 % | 834×274 | 24,8 % |
| 1366×768, 150 % — ventana lógica 910,7×512 | 464,3×118 | 11,8 % |
| Storyboard 1366×768, 100 % | 920×222 | 19,5 % |
| Storyboard 1280×720, 150 % — lógica 853,3×480 | 407×82,2 | 8,2 % |

Fuentes: [workspace.rs](../../src/workspace.rs), [design.rs](../../src/design.rs), [appearance_tests.rs](../../src/appearance_tests.rs). [Captura normal](evidence/workspace-1366.png), [storyboard compacto](evidence/storyboard-1280-150.png).

| ID | Prioridad/evidencia | Problema → mejora | Aceptación |
|---|---|---|---|
| UX-01 | P1 V/C | Inspector inicial de 370 y timeline de 300 consumen demasiado. Layout según espacio lógico: inspector recuperable, controles secundarios plegables y cabecera compacta. | A 1366×768/150 % se puede dibujar, seleccionar y detener reproducción sin controles fuera de alcance. |
| UX-02 | P1 V/C | Storyboard multiplica filas al estrecharse. Una fila estable con acciones primarias; propiedades del elemento seleccionado y acciones secundarias en desplegable. | Añadir pista, grabar, exportar y notas accesibles en ventana estrecha. |
| UX-03 | P2 V/C | Tres bandas de timeline dejan pocas capas visibles. Integrar controles por frecuencia y llevar FX/cámara secundarios a contexto. | Más capas visibles a igual altura; Play, frame, FPS y clave accesibles. |
| UX-04 | P2 V/C | Rótulos del rail de 8 puntos y controles compactos pequeños. Objetivos: rótulos 10–11, ayuda 12, botones habituales 28–32 unidades; compacto opcional. | Lectura y puntería comprobadas al 100/150/200 %. Son objetivos, no certificación normativa. |
| UX-05 | P2 V | Color salta a una segunda fila en las pestañas. Pestañas estables o selector con overflow explícito. | Cambiar panel no mueve inesperadamente su contenido. |
| UX-06 | P2 C/R | Recuperación de layout poco clara. Restablecer disposición y recordar Animación/Storyboard/Rigging por separado. | Se recupera cualquier panel/ventana con una acción. |
| UX-07 | P2 V/C | Preferencias grande incluso para categorías breves; scroll anidado en atajos. Alto adaptable y navegación estable. | Búsqueda, categoría y cierre alcanzables con teclado en ventana pequeña. |
| UX-08 | P3 C/R | Mínimo técnico 640×360 no implica usabilidad. Tests aceptan viewport ≥180×80. | Verificar controles y tareas, además de rectángulos dentro de ventana. |

No reduciría todo indiscriminadamente: primero eliminar bandas y mostrar controles por contexto. Botones diminutos empeorarían el problema.

## 2. Atajos, menús y command helper

| Registro | Con tecla inicial | Sin tecla inicial |
|---|---:|---:|
| Herramientas, incluidas heredadas | 20 | 16 |
| Acciones configurables | 8 | 36 |

Herramientas con tecla: Selection **V**, Object selection **G**, Lasso **L**, Transform **Q**, Mirror **M**, Brush **B**, Eraser **E**, Bucket **K**, Eyedropper **I**, Vector brush **Y**, Pen **P**, Nodes **A**, Width **W**, Line **N**, Rectangle **R**, Ellipse **O**, Hand **H**, Zoom **Z**, Symmetry **S**, Text **T**.

Acciones iniciales en Windows: deshacer **Ctrl+Z**, rehacer **Ctrl+Y**, orden **Ctrl+[ / ]**, **Ctrl+Shift+[ / ]**, encuadrar **Ctrl+0**, ocultar inspector **Ctrl+Shift+P**. macOS adapta Command y rehacer. [Inventario de herramientas](evidence/tool-bindings.tsv), [acciones](evidence/action-bindings.tsv).

Guardar, portapapeles, búsqueda Ctrl+K, Space y otros tienen rutas fijas fuera del registro editable. **No carecen de atajo**: el problema es que el sistema está dividido. Una acción sin tecla inicial sí puede asignarse desde preferencias.

Fuentes: [shortcuts.rs](../../src/shortcuts.rs), [studio.rs](../../src/studio.rs), [command_helper.rs](../../src/command_helper.rs), [main.rs](../../src/main.rs).

| ID | Prioridad/evidencia | Hallazgo → propuesta |
|---|---|---|
| UX-09 | P1 C | `main.rs:461–467` comprueba Command+S sin excluir Shift/Alt y guarda normal. Ctrl+Shift+S termina guardando normal. Registrar Save/Save As con modificadores exactos. |
| UX-10 | P1 C | `studio.rs:1498–1516` vacía la combinación anterior si coincide. Mostrar «Ya pertenece a X» y permitir reemplazar/cancelar. |
| UX-11 | P2 C | Nuevo, Abrir, Guardar como, Cerrar pestaña y Exportar general faltan en catálogo editable; no se encontraron manejadores Ctrl+N/O. Unificar registro, menú, búsqueda y preferencias. |
| UX-12 | P2 C | Operaciones de nodos, grupos y navegación de escenas/paneles tampoco forman un catálogo completo. Añadir familias y ámbitos; no asignar teclas a todo por obligación. |
| UX-13 | P2 C | Rail muestra nombre sin combinación; ocultar panel usa texto fijo pese a reasignación. Generar etiquetas desde el registro. |
| UX-14 | P2 C | Búsqueda ofrece acciones no disponibles y algunas no hacen nada. Indicar razón o paso siguiente; navegación con flechas y Enter. |
| UX-15 | P1 C | Animation Manager activa `clips.open` sin recuperar `sidebar_hidden`, al contrario que Biblioteca/Color. Invocarlo debe mostrar y enfocar el panel. |
| UX-16 | P2 C/R | Helper mezcla herramienta, gestos y referencia fija. Mantener overlay pequeño sin reservar espacio, contextual al gesto/selección y expandible bajo demanda. Comprobar legibilidad sobre dibujo multicolor, no solo blanco/gris. |
| UX-17 | P2 C/R | Copy/Paste/Delete deben respetar foco de texto, curvas, frames y objetos. El gráfico nuevo tiene botones pero no una ruta completa de teclado en su widget. |
| UX-18 | P3 R | Añadir filtro «sin asignar», búsqueda por combinación, conflictos, ámbito e importar/exportar perfil. Explicar alcance de Reset y teclas reservadas. |

Aceptación: reasignar actualiza menú/tooltip/helper; ningún atajo modifica un editor sin foco; no se pierde otra combinación sin una decisión visible; toda acción da resultado o explicación.

### Teclas propuestas, no implementadas

- Ctrl/Cmd+N Nuevo; +O Abrir; +Shift+S Guardar como; +W Cerrar pestaña; +Shift+E Exportar.
- F6 clave; F7 clave vacía; F5 ampliar exposición; Shift+F5 reducir; Shift+F6 eliminar clave.
- Ctrl/Cmd+G agrupar y Shift+Ctrl/Cmd+G desagrupar si el ámbito lo permite. **G a secas ya selecciona objetos.**
- Flechas, Shift+flechas y Ctrl/Cmd+0 deben enseñarse según contexto, no anunciarse como funciones nuevas.
- Storyboard/curvas/grabación: primero localizables y asignables; no ocupar letras globales arbitrarias ni activar micrófono por accidente. Validar todas las colisiones y preservar preferencias existentes.

## 3. Inspector y dibujo vectorial

Fuentes: [inspector.rs](../../src/inspector.rs), [object_workflow.rs](../../src/object_workflow.rs), [shape_mask.rs](../../src/shape_mask.rs), [typography.rs](../../src/typography.rs), [palette.rs](../../src/palette.rs).

| ID | Prioridad/evidencia | Hallazgo → mejora |
|---|---|---|
| UX-19 | P1 C | Pulsar picker de relleno/trazo en inspector de formas ejecuta `to_opaque()` (`inspector.rs:400–407`). Abrir no debe modificar alfa. Reproducir con transparencia y separar apertura de edición. |
| UX-20 | P1 V/C | Se mezclan ajustes de próxima forma y propiedades de selección. Encabezado persistente: herramienta, objeto, selección múltiple o capa. Transformación/apariencia arriba al seleccionar. |
| UX-21 | P2 V/C | Presión y degradado preceden ajustes habituales del pincel. Ancho/opacidad/suavizado primero; parámetros secundarios plegados. |
| UX-22 | P2 C/R | Object/Merge existen; efecto destructivo se explica principalmente en hover. Insignia visible, ayuda de una línea y alcance «dibujo nuevo». Distinguir protección/grupos locales de símbolos. |
| UX-23 | P2 C/R | Selección completa y parcial difíciles de distinguir. «Objeto completo / Fragmentos», preview antes de Delete y explicación de objetos protegidos. |
| UX-24 | P2 C/R | Relleno vinculado existe. Mostrar estado/fuente y acción de reparación si se rompe; no obligar a deducirlo arrastrando ambos componentes. |
| UX-25 | P2 C/R | Cuadrícula de esquinas 2×2 ya existe. Resaltar esquina enfocada en lienzo; al enlazar explicar qué radio se propagará; unidades/límites claros. |
| UX-26 | P2 C/R | Anillo permite radio interior, pero obliga a calcular grosor. Añadir control/lectura «Grosor del anillo» y preview de arco abierto/cerrado. |
| UX-27 | P2 C/R | Trim con Alt y selección parcial son operaciones diferentes. Nombres «Recortar trazo», «Quitar región de relleno», «Restar formas» según operación real; preview de resultado. |
| UX-28 | P2 C/R | Editar/Dibujar máscara existen. Banda «Editando máscara de X», destino y regreso claro. Dibujar nueva debe explicar que reemplaza el dibujo de máscara. |
| UX-29 | P2 C/R | Tangentes/nodos usan símbolos diminutos. Minidiagramas en tooltip, cantidad seleccionada y ruta abierta/cerrada; operaciones locales cerca de selección. |
| UX-30 | P2 V/C | Vinculados y favoritos no son recientes. Fila de recientes compartida entre capas, manteniendo favoritos manuales y vinculados separados. |
| UX-31 | P2 C/R | Cubo/multiframe necesitan ámbito visible: actual, claves seleccionadas, todos; cantidad afectada y resultado. |
| UX-32 | P3 C/R | Texto, pinceles especiales y estilos: probar nombres largos con inspector estrecho; valores mixtos explícitos, unidades y secundarios plegables. |

Aceptación propuesta: abrir/cerrar picker no muta objeto; cambio de propiedad produce un paso de undo coherente; relleno y contorno siguen juntos; selección nueva actualiza contexto sin saltos confusos de scroll. Estas pruebas no se ejecutaron íntegramente en la auditoría.

## 4. Timeline, curvas, storyboard y audio

Fuentes: [animation.rs](../../src/animation.rs), [channel_editor.rs](../../src/channel_editor.rs), [property_channels.rs](../../src/property_channels.rs), [storyboard.rs](../../src/storyboard.rs), [media.rs](../../src/media.rs); localización adicional de UI en inventario de superficies.

| ID | Prioridad/evidencia | Hallazgo → mejora |
|---|---|---|
| UX-33 | P2 V/C | Clave/vacía/exposición/AutoKey/tween necesitan jerarquía. Agrupar edición de frames y reproducción; nombre, tecla y resultado. AutoKey distinto de grabar audio. |
| UX-34 | P2 C/R | Escenas, clips y película comparten iconos/terminología. Escena del proyecto, plano/panel dentro de escena, clip reutilizable: mismos términos en selector/arrastre/exportación. |
| UX-35 | P2 C | Curvas de timing y canales de valores tienen nombres próximos. Una entrada con pestañas Timing/Valores y destino seleccionado; distinguir progreso normalizado de unidades reales. |
| UX-36 | P2 C/R | Gráfico de valores se autoencuadra sin navegación completa de zoom/pan/regla temporal. Añadir frames, unidades, encuadrar selección y zoom por eje. |
| UX-37 | P2 C | Colisiones al mover/reescalar claves pueden rechazarse sin mensaje. Mostrar causa y preview; explicar reemplazo al pegar. Teclado propio con foco. |
| UX-38 | P2 C | Fondo del gráfico gris 28 y rejilla 60 fijos con texto de tema: riesgo en temas claros. Tokens específicos y medir contraste. No se validó visualmente el gráfico en el fixture fallido. |
| UX-39 | P2 C/R | Curvas con selección inválida pueden no mostrar contenido. Estado vacío «Selecciona objeto/canal»; título y destino siguen selección. |
| UX-40 | P2 V/C | Marcos de escena, notas y duración real ya existen. Reforzar nombres/jerarquía además del color; inserción y destino al arrastrar. |
| UX-41 | P2 C/R | Trim de panel desplaza siguientes: «Ripple» visible y duración resultante. Autoscroll y zoom alrededor de cursor; escena completa distinta de panel. |
| UX-42 | P2 C/R | Notas se estrechan con zoom. Resumen debajo y editor completo del panel seleccionado; editar no exige alargar plano. |
| UX-43 | P2 V/C | Importar/pista/grabar compiten en cabecera. Audio: +pista/importar; transporte: grabar. Destino, nivel, tiempo y Stop inequívocos; informar si toma amplía último plano. |
| UX-44 | P2 C/R | Mostrar frames y segundos al editar. Diferenciar audio global/pista/clip/escena. Mute/solo/lock con semántica y etiqueta, no solo color. |
| UX-45 | P3 C/R | PDF/vídeo son salidas distintas: conservar dos acciones y preview/rango. PDF: paneles/notas; vídeo: duración/FPS/audio. Overlay de borrador con opacidad y estado de referencia. |

No reconstruiría el storyboard: ya tiene editor separado, clonación, audio multipista, arrastre, trim, grabación, notas, marcos y exportación. Hay que hacer los flujos predecibles y que quepan.

## 5. Rigging, luces, efectos y biblioteca

| ID | Prioridad/evidencia | Hallazgo → mejora |
|---|---|---|
| UX-46 | P2 V/C | Create Character, Set Up Character, Create/Pose y ventanas compiten. Recorrido Preparar → Vincular → Probar pose → Animar, conservando guías existentes. Padre/pieza/control seleccionado visibles. |
| UX-47 | P2 C/R | Estructura, pose de prueba y animación pueden confundirse. Insignia de modo y si crea claves; controles faciales plegables/reposicionables y recuperación. |
| UX-48 | P2 V/C | Luces presenta parámetros técnicos al mismo nivel. Básico: posición/color/intensidad/alcance; avanzado: superficie/sombra. Conservar manipuladores/diagramas; aclarar receptores y alcance por capas. |
| UX-49 | P2 C/R | Ocultar FX/luces/blur en preview no es desactivar para exportación. Etiquetas explícitas y resumen de salida; orden de FX numerado o con flechas. |
| UX-50 | P2 V/C | Biblioteca principal sin buscador textual visible en ruta revisada; Animation Manager sí tiene búsqueda. Añadir búsqueda de recursos, tipo y estado de uso, miniaturas y menú contextual. |
| UX-51 | P3 V/C | Home tiene categorías útiles. Placeholders de ejemplos deben indicar carga y qué enseña cada ejemplo. Headless sin miniaturas no demuestra fallo de generación en app real. |
| UX-52 | P3 C/R | Ventanas flotantes de referencia/profundidad/personaje necesitan ubicación recordada, recuperación y cierre/Escape coherente. No trasladarlas todas al inspector. |

## 6. Feedback, exportación, idioma y accesibilidad

| ID | Prioridad/evidencia | Hallazgo → mejora |
|---|---|---|
| UX-53 | P1 C | Avisos duran seis segundos y no admiten interacción. Repetir error idéntico no reinicia aviso si texto no cambia. Errores persistentes con Cerrar/Copiar; éxito breve; última tarea consultable. |
| UX-54 | P1 C/R | Resultado de exportación va a status. Resultado persistente con ruta y Abrir archivo/carpeta; fases render/codificar/escribir y cancelación diferenciadas. No atribuir fallo a antivirus sin evidencia. |
| UX-55 | P2 V | La captura inglesa muestra «SPF» donde representa FPS (la fuente usa `tr("FPS")`). Corregir traducción/etiqueta, no la tasa de frames. FFmpeg ocupa bloque técnico grande: preparación guiada y ruta avanzada plegada, conservando configuración automática. |
| UX-56 | P2 C/R | Gráfico tiene cadenas sin traducción: Hold, Copy keys, Time %, Link tangents y Property curves. Igualdad de claves en catálogos no asegura cubrir texto nuevo. Comprobar literales y glosario. |
| UX-57 | P2 C/R | Hover no basta para teclado/tableta. Ayuda al foco y alternativas de menú a gestos esenciales; probar Tab, foco visible y nombres de botones sin texto con lector de pantalla. No declarar inaccesibilidad sin prueba. |
| UX-58 | P2 V/C/R | Texto secundario pequeño; colores de selección/capas/rig compiten. Separar semántica y contenido; probar temas, estados y deficiencias cromáticas. |
| UX-59 | P3 C/R | Mezcla de idiomas, mayúsculas y tecnicismos. Capitalización/unidades/decimales/plurales consistentes. Nunca traducir nombres del usuario. |
| UX-60 | P2 C/R | Operaciones largas: fase, alcance, cancelación efectiva y resultado. Evitar confirmaciones en cada edición reversible; reservar para descartar trabajo no recuperable. |

## 7. Iconografía

[Revisión individual de 141 variantes](ICON_REVIEW.md), [atlas](evidence/all-icons.png). Normal a 18 y activo solicitado a 24; `design::draw` limita geometría a 20. Tamaño gráfico y hitbox son distintos.

Conservar lenguaje lineal, azul activo y familias archivo/carpeta/transporte/nodos. Los rellenos de claves y extremos son semánticos, no inconsistencias por sí mismos.

Cambios prioritarios:

1. Eyedropper demasiado próximo a Brush: pipeta reconocible.
2. Mirror/Symmetry comparten dibujo: reflejo puntual frente a eje de dibujo.
3. Bones/IK y WeightPaint/AutoWeights también comparten dibujo: variantes de objetivo y automatización.
4. Settings/Adjust demasiado próximos; Properties necesita identidad de panel y ocultar panel una flecha.
5. Film representa escenas, clips, gestor y preview: variantes semánticas.
6. Trim usa tijeras de Cut: añadir contorno/segmento.
7. Width debe mostrar grosor; Puppet un pin; Head no parecer cuenta de usuario.
8. PDF: documento PDF; Exposure sheet: tabla, no pila.
9. Pinceles: diferenciación que sobreviva a tamaño real, no detalles microscópicos.
10. Glifos de recursos `▧`, `▶`, `♪` en `media.rs:3842`: sustituir por sistema propio para evitar dependencia tipográfica. × y cheurones pueden conservarse con hitbox/alineación comunes.

No redibujar un icono solo por ser pequeño: a veces necesita texto o agrupación. Acciones raras/destructivas suelen necesitar icono + texto.

## 8. Ya existe: conservar y hacer visible

- G para objetos, Ctrl+0, ocultar propiedades, orden por teclado y movimiento fino.
- Object/Merge, protección y grupos locales: no hace falta convertir todo en símbolos.
- Apariencia por objeto, añadir trazo y escala persistente. No volver a denunciar bugs antiguos sin reproducirlos.
- Esquinas editables 2×2, óvalo paramétrico, radio interior, Alt desde centro y Shift+Alt.
- Máscaras editables, relleno vinculado y recorte de relleno.
- Ctrl+K y preferencias de navegación touchpad/mouse.
- Storyboard independiente, borrador, notas, audio, animatic y PDF.
- Tiradores/canales de curvas y controles de rig: mejorar acceso antes de añadir otro editor.
- Recuperación, conflictos de guardado y FFmpeg asistido.

## 9. Implementación recomendada por tandas

S/M/L son esfuerzo relativo, no plazos. No hacer 60 cambios simultáneos.

| Tanda | Resultado | IDs | Esfuerzo |
|---|---|---|---|
| 1 | Guardado exacto, conflictos de tecla, panel, alfa, errores, FPS | 09, 10, 15, 19, 53, 55 | S/M |
| 2 | Espacio adaptable y contexto del inspector | 01–08, 20–21 | L |
| 3 | Una lógica de comandos y foco | 11–18 | M/L |
| 4 | Dibujo comprensible | 22–32 | M |
| 5 | Animación y montaje | 33–49 | L |
| 6 | Recursos, salida, idiomas y accesibilidad | 50–60 + iconos | M/L |

Mejorar iconos durante cada tanda. Comparar siempre el mismo proyecto/tamaño para no perder espacio ganado.

## 10. Pruebas de aceptación propuestas

Son pruebas para la implementación, **no resultados ya superados**.

| Flujo | Tarea | Comprobar |
|---|---|---|
| Inicio | Proyecto, dos formas, recuperar panel | Descubrible sin explicación; ninguna acción silenciosa. |
| Vector | Taza, esquinas, asa, sombra y alfa | Modo/selección/contorno/relleno y undo claros. |
| Teclas | Cambiar G, conflicto y restauración | Sin pérdida inadvertida; ayudas actualizadas. |
| Foco | Copiar/borrar texto, claves, frames, objetos | Solo ámbito enfocado; Escape coherente. |
| Animación | Exposición, clave, easing y valor X | Timing/valor, unidades y destino entendidos. |
| Rig | Vincular brazo, probar y animar | Diferenciar estructura, pose y claves. |
| Máscara | Crear, pluma, invertir, salir | Objetivo, regreso y undo claros. |
| Storyboard | Dos escenas/seis paneles/reordenar/trim | Inserción/ripple/autoscroll/notas a cualquier zoom. |
| Audio | Dos pistas, trim, voz y Stop | Destino, grabación y extensión de duración explícitos. |
| Export | MP4/PDF, carpeta sin permiso, repetir error | Ruta recuperable; errores persistentes; fases. |
| Layout | 1280/1366 al 100/150/200 %, panel abierto/cerrado | Controles primarios alcanzables, no solo «no crashea». |
| Idioma/tema | ES/EN/traducción larga, claro/oscuro | Sin truncados críticos, unidades y contraste. |
| Accesibilidad | Teclado/touchpad/tableta reales y lector | Alternativas a hover/arrastre y nombres accesibles. |
| Persistencia | Reabrir tras personalizar | Estado, atajos y valores sin contaminar otros documentos. |

## 11. Cobertura por superficie

| Superficie | Cobertura y límite |
|---|---|
| Home/documentos/pestañas/guardado | Código + Home; sin diálogos nativos reales. |
| Menús/rail/viewport/timeline | Código + tamaños y escala simulada; sin hardware. |
| Inspector/pincel/rig | Código + capturas; no todas las selecciones. |
| Nodos/formas/máscaras/selección parcial | Código/atlas; fixture de nodos sin selección. |
| Texto/apariencia/grupos | Código; pendiente fuentes largas en ventana estrecha. |
| Color/favoritos/vinculados | Código + captura; sin nueva prueba física del cuentagotas. |
| Biblioteca/Animation Manager | Código + Biblioteca pequeña de muestra. |
| Curvas timing/valores | Código; fixture no abrió ventana de valores. |
| Personajes/rostro/maniquí | Código + Bones; no todos los flotantes capturados. |
| Cámara/profundidad/luces/FX | Código + luz; sin todas las combinaciones ni benchmark. |
| Storyboard/escenas/notas | Código + dos tamaños; muestra de dos paneles. |
| Audio/vídeo/referencia | Código; sin grabación física. |
| MP4/PDF | Código + diálogo vídeo; sin archivos exportados en esta auditoría. |
| Preferencias | Seis capturas + código; no todos los idiomas. |
| Helper/búsqueda/teclas | Inventario ejecutado + código; no todas las combinaciones. |
| Iconos | 141 variantes renderizadas/revisadas + glifos externos. |

La mejora de mayor impacto conserva la personalidad actual: espacio, estado y previsibilidad primero, pulido selectivo después. La auditoría es trazable y amplia; no sustituye los recorridos humanos pendientes.
