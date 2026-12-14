# UI/UX · sexta tanda: rigging, luces y efectos

Continuación de la [quinta tanda](../UI_UX_FIFTH_BATCH_2026-12-14/README.md) y de la [auditoría](../UI_UX_AUDIT_1.1.0_2026-12-13/INFORME.md). Se mantiene el estilo y la versión 1.1.0 Storyboard Edition. No cambia el formato de los documentos ni se publica nada.

## Cambios

- **Rigging con contexto**: estado explícito de creación de esqueleto, edición de anclas/reposo, pintado de pesos, pose animada o pose de prueba. Se distingue qué operaciones escriben claves y qué modo es solo previsualización. Se muestra el fotograma local del rig al animar, el hueso seleccionado, su padre y las piezas seleccionadas. La guía Preparar → Vincular → Probar pose → Animar acompaña a las acciones existentes, sin añadir un asistente obligatorio.
- **Personajes**: el editor identifica Dibujo/Reposo/Prueba de pose. Controles faciales secundarios plegados inicialmente y ventana de control de poses plegable, movible y redimensionable. Restablecer disposición sigue recuperando las ventanas. Las acciones de edición y sus métodos de deformación se conservan.
- **Luces**: color, intensidad, posición, alcance/radio y dirección/ángulo de cono cuando corresponde quedan en primer plano. Patrón de foco, superficie/sombreado, máscara y sombra proyectada son grupos plegables. Se conserva el acceso a todos los controles, receptores, gizmos y curvas.
- **Receptores y claves de luz**: nombres de receptores seleccionados, aviso si falta una referencia y explicación del ámbito por capas. Se indica si el inspector edita la luz base, una clave existente o creará una clave al cambiar un valor.
- **Visor frente a exportación**: las ayudas de luces/FX/desenfoque aclaran que el interruptor es solo del visor. Un indicador discreto permite restaurar el preview completo; los inspectores de composición también ofrecen esa acción. El diálogo de exportación explica que usa las luces y efectos activos, independientemente de los interruptores del visor; SVG incluye una aclaración sobre aproximaciones.
- **Orden de FX**: numeración según aplicación real (1 primero), flechas para aplicar antes/después, además del arrastre existente. Reordenar conserva los parámetros, las claves de cada banda y la correspondencia de los canales de curvas. Las filas se adaptan mediante salto de línea en espacios estrechos. El ojo de cada efecto se distingue del interruptor global: activa/desactiva ese efecto también para exportar.
- Textos nuevos en español e inglés; fallback inglés explícito en el resto de catálogos. README actualizado.

## Cobertura de auditoría

| Hallazgo | Resultado |
|---|---|
| UX-46 | Jerarquía y recorrido del rig, contexto de hueso/padre/piezas y ayudas de las entradas de preparación. |
| UX-47 | Estado de estructura/pesos/pose/prueba y comportamiento de claves visible; paneles faciales plegables. |
| UX-48 | Controles de luz básicos y avanzados, receptores explícitos, ámbitos y claves. |
| UX-49 | Separación visor/salida, restauración de preview y orden numerado con flechas. |
| UX-50 | Búsqueda, filtros y acciones de biblioteca ya incorporados en la segunda tanda; se conservan. |
| UX-52 | Recuperación de ventanas existente conservada; se mejora el plegado del controlador facial. Las demás ventanas flotantes y la accesibilidad global corresponden al cierre transversal. |

No se sustituye el motor de rigging, iluminación o composición. No se introduce trabajo de renderizado adicional proporcional al proyecto por mover el ratón, ni copias profundas del documento en estas rutas. La lectura de nombres utiliza los receptores del inspector y las piezas ya consultadas por el panel.

## Verificación

- `cargo test --locked`: **644 aprobadas, 0 fallidas, 75 ignoradas**, 9,73 s de ejecución. [Registro](evidence/TESTS.txt).
- Captura automatizada de la interfaz real: **7 vistas**, prueba aprobada. [Registro](evidence/CAPTURES.txt).
- Clippy y presupuesto Windows: **ninguna advertencia nueva**, 310 existentes; baseline sin modificar. [Registro](evidence/CLIPPY.txt).
- `cargo fmt --all -- --check` y `git diff --check`: aprobados.
- `cargo build --release --locked`: **aprobado**, 1 min 35 s. Ejecutable del lanzador actualizado. [Registro](evidence/RELEASE.txt).

Las pruebas nuevas simulan el clic en las flechas de FX y verifican reordenación de las claves y canales, undo y bloqueo de la capa. También comprueban que ver el inspector de luz no añada claves, que restaurar el visor no modifique documento/historial y que los estados del rig distingan estructura, pesos, animación y prueba.

Las capturas comprueban distribución, estados y legibilidad; algunas muestran el trabajo de composición en curso. No certifican la finalización del render ni sustituyen las pruebas de renderizado existentes. No se ha probado hardware de tableta, ni se han ejecutado builds de macOS/Linux en esta tanda.

## Capturas

- [Crear esqueleto](evidence/rig-build.png) · [Pose en ventana estrecha](evidence/rig-pose.png) · [Pesos](evidence/rig-weights.png)
- [Luz puntual](evidence/point-light.png) · [Foco en ventana estrecha](evidence/spot-light-compact.png)
- [Orden de efectos](evidence/fx-order.png) · [Visor simplificado en tema claro](evidence/fx-preview-light.png)
