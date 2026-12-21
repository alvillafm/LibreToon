# LibreToon 1.2.0 — UI & Workflow Edition · cierre técnico

Revisión de código, dependencias y regresiones para preparar la versión. No se publica, etiqueta ni sube ningún cambio automáticamente.

## Correcciones de cierre

1. **Rutas del actualizador Windows.** Rechazo previo a escribir de alias de dispositivos como CON/NUL/COM/LPT (incluidos extensiones y dígitos especiales), caracteres prohibidos, componentes demasiado largos y rutas ambiguas. Se conservan las comprobaciones de traversal, duplicados, límites de expansión e integridad. Es endurecimiento defensivo; no se atribuye una explotación remota demostrada.
2. **Máscara huérfana como última capa.** Eliminarla crea una capa vacía editable y permite deshacer, en lugar de dejar una máscara imposible de quitar.
3. **Identidad única.** El título se define en `src/release.rs` y se comparte con los recursos de Windows. Créditos, información de versión y metadatos de macOS usan el nombre final. La versión numérica sigue siendo 1.2.0.

## Dependencias

Se utilizó cargo-audit 0.23.0, con RustSec sin exclusiones de advisories ni filtros de plataforma. Base: commit `6fe4086e32f60eab01f048dee05c271c9b681994`, actualización `2026-12-20T23:22:42+01:00`.

La primera pasada detectó cuatro vulnerabilidades registradas, diez avisos `unsound`, seis versiones retiradas y cuatro avisos de mantenimiento. Se corrigieron con:

| Dependencia | Antes | Después |
|---|---|---|
| serde_json | 1.0.154 | 1.0.157 |
| url | 2.5.8 | 2.5.9 |
| rustix | 1.1.5 | 1.1.6 |
| heapless | 0.8.0 | 0.9.4 |
| serde/core/derive | 1.0.229 | 1.0.230 |
| async-executor | 1.14.0 | 1.14.1 |
| owned_ttf_parser | 0.25.1 | 0.25.3 |
| ab_glyph (adaptador de fuentes Linux) | 0.2.32 | 0.2.33 |
| pin-project-lite | 0.2.17 | 0.2.19 |

`form_urlencoded` se actualiza a 1.2.3 con url. El cambio de heapless usa un backport local mínimo de rstar, con su código fuente geométrico intacto y licencias incluidas: [detalle](../vendor/rstar/LIBRETOON_PATCH.md).

**Resultado final de RustSec: 0 vulnerabilidades, 0 avisos unsound y 0 versiones retiradas. Permanecen 4 avisos unmaintained**, que no se han silenciado:

- [RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192.html): ttf-parser 0.25.1, utilizado en fuentes y contornos.
- [RUSTSEC-2026-0371](https://rustsec.org/advisories/RUSTSEC-2026-0371.html): zbus_names 4.3.5.
- [RUSTSEC-2026-0370](https://rustsec.org/advisories/RUSTSEC-2026-0370.html): zvariant 5.15.1.
- [RUSTSEC-2026-0372](https://rustsec.org/advisories/RUSTSEC-2026-0372.html): zvariant_derive 5.15.1.

Los tres últimos pertenecen a los portales Linux. Los advisories no ofrecen una versión parcheada de esas líneas. Su sustitución requiere una migración controlada del motor de fuentes/portales, con pruebas específicas; no se cambia ese comportamiento mediante una sustitución incompatible durante el cierre. Son deuda de mantenimiento declarada, sin equivaler a certificar que esas bibliotecas no puedan tener fallos desconocidos.

[Resultado completo de RustSec](RELEASE_1.2.0_EVIDENCE/RUSTSEC.json).

## Alcance de la revisión

Se revisaron las rutas de archivos del actualizador y su verificación, límites de importación/decodificación, contenedores nativos, SVG/FLA como datos, nuevos vínculos de máscaras y la propiedad/cierre de la conexión Wayland. Se conservaron las protecciones existentes; no se ejecutan scripts de documentos importados.

Es una revisión y regresión automatizada, no una prueba de penetración independiente ni una garantía de ausencia de vulnerabilidades.

## Verificación

- Suite completa con dependencias finales: **676 aprobadas, 0 fallos y 79 ignoradas**, 17,81 s. Las pruebas ignoradas no se cuentan como aprobadas. [Registro](RELEASE_1.2.0_EVIDENCE/TESTS.txt).
- Empaquetado Python: **37 pruebas aprobadas**, con herramientas/escáneres simulados. No constituye un escaneo antivirus del ejecutable. [Registro](RELEASE_1.2.0_EVIDENCE/PACKAGING_UNIT_TESTS.txt).
- Clippy de la aplicación: sin avisos nuevos, 311 existentes dentro del presupuesto. El código upstream de rstar expone además 19 avisos de estilo de lifetimes al compilarlo como dependencia local; no se han ocultado ni modificado sus algoritmos.
- `cargo check --target x86_64-unknown-linux-gnu --all-targets --locked`: correcto. En Windows se utilizó el shim de metadatos ALSA descrito en la revisión Wayland; comprueba tipos/API, no enlaza ni ejecuta Linux.
- `cargo fmt --all -- --check`: correcto.
- Build release Windows: **correcto**, 2 min 33 s. [Registro](RELEASE_1.2.0_EVIDENCE/RELEASE_WINDOWS.txt). ProductName verificado exactamente como **LibreToon 1.2.0 — UI & Workflow Edition**, con FileVersion/ProductVersion 1.2.0. [Identidad](RELEASE_1.2.0_EVIDENCE/WINDOWS_IDENTITY.txt).

La comprobación Linux detectó la incompatibilidad de ab_glyph 0.2.32 con owned_ttf_parser 0.25.3; actualizar ab_glyph a 0.2.33 la resolvió sin sustituir el motor de fuentes.

[Clippy](RELEASE_1.2.0_EVIDENCE/CLIPPY.txt) · [Comprobación de tipos Linux](RELEASE_1.2.0_EVIDENCE/LINUX_TYPECHECK.txt).

## Pendientes de plataforma

- GNOME/Mutter con una tableta física y otros compositores: [lista de aceptación](WAYLAND_TABLETS.md).
- Compilar, lanzar y probar los paquetes reales de Linux/macOS, incluyendo permisos de micrófono, diálogos y exportación. La comprobación cruzada de Linux no enlaza ni ejecuta un binario Linux.
- Firma/notarización y controles de distribución deben ejecutarse en sus entornos antes de atribuirles un resultado.

## Material de publicación

- [Notas completas para GitHub](RELEASE_NOTES_1.2.0.md).
- [Anuncio para Discord](ANNOUNCEMENT_1.2.0_DISCORD.md).
- [Lista de cierre/publicación](RELEASE_1.2.0_CHECKLIST.md).
