# Revisión individual de iconos

141 variantes renderizadas con el código de `design.rs`, a tamaño de interfaz. Ver [atlas](evidence/all-icons.png) y [usos por fuente](ICON_USAGE.csv).

El veredicto no implica implementación. «Conservar» significa que no se detectó una ambigüedad suficiente para justificar redibujarlo, no que todos sus usos estén validados con usuarios. El área pulsable y la etiqueta deben evaluarse aparte.

| Variante | Veredicto | Motivo / actuación |
|---|---|---|
| `Adjust` | Diferenciar | Demasiado próximo a Settings. Reservar deslizadores a ajuste de valores. |
| `Align0` | Conservar + tooltip | Familia de alineación/distribución coherente. Mostrar destino (selección/escenario), nombre y estado habilitado. |
| `Align1` | Conservar + tooltip | Familia de alineación/distribución coherente. Mostrar destino (selección/escenario), nombre y estado habilitado. |
| `Align2` | Conservar + tooltip | Familia de alineación/distribución coherente. Mostrar destino (selección/escenario), nombre y estado habilitado. |
| `Align3` | Conservar + tooltip | Familia de alineación/distribución coherente. Mostrar destino (selección/escenario), nombre y estado habilitado. |
| `Align4` | Conservar + tooltip | Familia de alineación/distribución coherente. Mostrar destino (selección/escenario), nombre y estado habilitado. |
| `Align5` | Conservar + tooltip | Familia de alineación/distribución coherente. Mostrar destino (selección/escenario), nombre y estado habilitado. |
| `Align6` | Conservar + tooltip | Familia de alineación/distribución coherente. Mostrar destino (selección/escenario), nombre y estado habilitado. |
| `Align7` | Conservar + tooltip | Familia de alineación/distribución coherente. Mostrar destino (selección/escenario), nombre y estado habilitado. |
| `Corner0` | Conservar + asociación espacial | Cuadrícula 2×2 y punto identifican esquina. Resaltar la esquina correspondiente del lienzo al enfocar. |
| `Corner1` | Conservar + asociación espacial | Cuadrícula 2×2 y punto identifican esquina. Resaltar la esquina correspondiente del lienzo al enfocar. |
| `Corner2` | Conservar + asociación espacial | Cuadrícula 2×2 y punto identifican esquina. Resaltar la esquina correspondiente del lienzo al enfocar. |
| `Corner3` | Conservar + asociación espacial | Cuadrícula 2×2 y punto identifican esquina. Resaltar la esquina correspondiente del lienzo al enfocar. |
| `Fx` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Bulb` | Conservar | Luz entendible. Distinguir herramienta de pincel de iluminación por contexto. |
| `Mouth` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `CommandHelper` | Conservar con texto | Concepto abstracto: tooltip con tecla y ejemplo. No ampliar botón para compensar. |
| `StoryboardDraft` | Conservar con variante | Buena referencia de boceto/personaje. Abrir editor y mostrar overlay necesitan estado o insignia diferente. |
| `Microphone` | Conservar | Locución clara. Añadir estado activo, dispositivo y nivel; no depender solo de rojo. |
| `Stop` | Conservar | Cuadrado correcto. Contexto de audio/reproducción y nombre accesible. |
| `Minus` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Pin` | Conservar | Pin convencional; no reutilizar indistintamente para posición absoluta y anclaje. |
| `Tag` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Audio` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `LayerAdd` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `LayerRemove` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `FolderRemove` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `KeyAdd` | Conservar + texto | Familia coherente; explicar insertar clave y no ampliar exposición. |
| `AutoKey` | Afinar estado | A+clave puede ser ambiguo. Estado activo inequívoco y etiqueta Auto key; distinto de micrófono. |
| `BlankKeyAdd` | Conservar + texto | Hueco distingue clave vacía; tooltip y atajo. |
| `KeyRemove` | Conservar + texto | Eliminar clave, diferenciar de borrar contenido del dibujo. |
| `FrameExtend` | Conservar + texto | Exposición más larga; nombre/tecla más importantes que redibujo. |
| `FrameShorten` | Conservar + texto | Exposición más corta; nombre/tecla más importantes que redibujo. |
| `Reference` | Crear variante contextual | Paisaje correcto para imagen. Shift & Trace necesita dibujos desplazados/superpuestos. |
| `PingPong` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Grid` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Snap` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Depth` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Focus` | Diferenciar uso | Punto/foco óptico frente a encuadre Fit; etiqueta y variante si comparten zona. |
| `Blur` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Info` | Aclarar semántica | Dibujo es interrogación. Usar para ayuda; para información usar i o renombrar familia. |
| `SendBack` | Afinar lectura | Pila y flecha al extremo; distinguir de un paso con tooltip/atajo dinámico. |
| `StepBack` | Afinar lectura | Un paso visible; misma familia, distinta profundidad final. |
| `StepFront` | Afinar lectura | Un paso visible; no confiar solo en una raya diminuta. |
| `BringFront` | Afinar lectura | Destino extremo/pila visible; tooltip y atajo dinámico. |
| `Bones` | Diferenciar | Comparte dibujo exacto con IK. Conservar hueso para estructura. |
| `Puppet` | Redibujar variante | Pin de deformación reconocible, no solo una diana. |
| `IK` | Redibujar variante | Cadena con objetivo en extremo para cinemática; no repetir Bones. |
| `WeightPaint` | Diferenciar | Comparte dibujo con AutoWeights; pincel sobre influencia para edición manual. |
| `AutoWeights` | Redibujar variante | Añadir automatización a influencia; no confundir con pintar pesos. |
| `Keyframe` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `FolderPlus` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Rename` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Home` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Text` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Airbrush` | No priorizar | Entrada heredada oculta en preferencias. No ocupar espacio de rail con ella. |
| `SketchBrush` | Afinar | Boceto reconocible y tooltip; no solo una inclinación distinta. |
| `Pressure` | Conservar con estado | Representa presión, no interruptor universal de pincel. Explicar activado/entrada actual. |
| `Mannequin` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Head` | Diferenciar | Parece avatar/cuenta. Silueta de personaje/cabeza según acción real. |
| `Loop` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Tween` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `CapRound` | Conservar + preview | Relleno intencionado para representar extremo. |
| `CapFlat` | Afinar preview | Distinción con square es sutil; previsualizar extremo de trazo a mayor tamaño en tooltip. |
| `CapSquare` | Afinar preview | Mostrar extensión respecto al punto final; evitar depender de miniatura sola. |
| `CapTriangle` | Conservar + preview | Punta clara; misma escala y longitud de muestra que otros extremos. |
| `New` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Open` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Save` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `SaveAs` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Export` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Undo` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Redo` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Brush` | Diferenciar familia | Conservar base; distinguir raster/estándar de vector y boceto con insignia legible. |
| `VectorBrush` | Afinar | V/curva o punta diferenciada que sobreviva a 18; evitar microdetalle. |
| `FillBrush` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `ShadeBrush` | Conservar + contexto | Luna como sombreado aceptable; indicar pintar frente a sombra calculada. |
| `LightBrush` | Conservar + contexto | Iluminar pintando no es añadir luz de escena; nombre y preview. |
| `Ruler` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Symmetry` | Diferenciar | Mismo dibujo que Mirror. Eje y trazos reflejados para simetría en vivo. |
| `Perspective` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Camera` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Lock` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Folder` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Mask` | Conservar con etiqueta | Clipping y máscara de forma requieren nombres/alcance distintos. |
| `ShapeMask` | Conservar con estado | Diferenciable de clipping; añadir modo de edición y destino, no cambiar solo dibujo. |
| `Last` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Symbol` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Library` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Mirror` | Redibujar variante | Reflejo de objeto con flecha; diferenciar del modo de dibujo simétrico. |
| `Bucket` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Width` | Redibujar | Mostrar estrecho/ancho de un trazo; figura actual puede parecer ojo o control de navegación. |
| `Pen` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Node` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `NodeCorner` | Conservar + diagrama | Correcto en familia; tooltip ampliado y efecto sobre tangentes. |
| `NodeSmooth` | Conservar + diagrama | Mostrar continuidad y diferencia frente a symmetric. |
| `NodeSymmetric` | Conservar + diagrama | Mostrar longitudes ligadas; a 18 no es autosuficiente. |
| `NodeAuto` | Conservar + diagrama | Automatización con preview y etiqueta; detalle fino pequeño. |
| `JoinNodes` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `SplitNodes` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Simplify` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Rectangle` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Trash` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Plus` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Copy` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `SwapColors` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `ResetColors` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Cut` | Conservar; separar Trim | Correcto para portapapeles. Vector Trim necesita contorno/segmento propio. |
| `Paste` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Stage` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Minimize` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Maximize` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Close` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Play` | Conservar; separar preparación | Correcto para reproducir. Prepare preview no debe prometer reproducción inmediata. |
| `Pause` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `First` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Previous` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Next` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Onion` | Conservar | Cebolla literal y reconocible con tooltip. No reutilizar para borrador storyboard. |
| `Eye` | Conservar | Visibilidad. Para audio usar mute/altavoz en vez de reinterpretar ojo. |
| `EyeOff` | Conservar | Oculto claro; diferenciable también sin color. |
| `Layers` | Conservar; separar tabla | Pila correcta para capas/objetos. Exposure sheet requiere rejilla/tabulación. |
| `Film` | Crear variantes | Escena, clip, gestor y preview requieren contexto o variante; conservar familia. |
| `Settings` | Diferenciar uso | Properties, panel y ajustes no son equivalentes. Panel con controles; ocultación con flecha. |
| `DocumentSettings` | Conservar; separar PDF | Correcto para propiedades de documento. Export PDF debe usar documento PDF. |
| `Preferences` | Conservar | Engranaje apropiado para preferencias globales, no para cada propiedad. |
| `Select` | Conservar | Flecha convencional; explicar selección parcial frente a objetos completos. |
| `Transform` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Rotate` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Fit` | Conservar con contexto | Encuadrar viewport; no usar como sustituto de foco óptico. |
| `Lasso` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `PolygonSelect` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Wand` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Object` | Conservar + explicación | Cursor en objeto útil; diferenciar de Selection con tooltip, G y modo de selección. |
| `Eraser` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Eyedropper` | Redibujar | Demasiado próximo a Brush; depósito/punta de pipeta reconocibles a 18. |
| `Line` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Ellipse` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Polygon` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Pan` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |
| `Zoom` | Conservar | Silueta compatible con la familia y función básica. Mantener escala, color de estado, nombre accesible y tooltip contextual. |

## Reglas transversales

- Mantener retícula base de 20 y grosor óptico coherente. La geometría se limita hoy a 20 aunque la caja sea mayor; revisar escalado sin agrandar todos los botones.
- Los puntos/claves/play/extremos rellenos son semánticos: no convertir todo a contorno solo por uniformidad.
- Validar normal, hover, activo, desactivado y foco en tema claro/oscuro a 100/150/200 %.
- No usar solo color para grabación, selección, mute, bloqueo o modo de edición.
- Menú, búsqueda, toolbar y helper deben usar la misma semántica y atajo. Una familia puede tener variantes; una misma silueta no debe representar conceptos incompatibles.
- Acciones destructivas o poco frecuentes necesitan texto además de icono. No confiar en aprender símbolos nuevos.

## Fuera del enum Icon

| Elemento | Evaluación |
|---|---|
| Recursos `▧`, `▶`, `♪` (`media.rs:3842`) | Sustituir por iconos propios de imagen/vídeo/audio; la fuente cambia peso y alineación. |
| Cierre `×`, cheurones y más/menos tipográficos | Convencionales; conservar si tienen misma caja, foco, tooltip y alineación que botones vectoriales. |
| Claves, tiradores, marcadores de timeline y overlays | Son también lenguaje visual: revisar tamaño/hitbox/estado por contexto; no quedan certificados por el atlas de botones. |
| Miniaturas de recurso/escena | Son contenido, no iconos del sistema. Conservar previews reales y fallback reconocible mientras cargan. |

Cambiar primero Eyedropper, Mirror/Symmetry, IK/AutoWeights y los usos de Film/Settings/Trim/PDF. El resto puede pulirse por familias sin perder identidad.
