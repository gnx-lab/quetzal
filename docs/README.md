# Documentación de Quetzal

Empieza por el [sitio público de GNX Lab](https://gnx-lab.github.io/quetzal/) para entender el producto, o sigue las guías de este repositorio para instalarlo y operarlo. El sitio se publica desde la organización y los instalables verificados se mantienen en su canal de releases original.

- [Arquitectura y límites](architecture.md): qué decide cada componente y qué evidencia respalda sus capacidades.
- [Instalar e iniciar una sesión](../apps/runtime/README.md#primera-sesión) · [Acceso privado](../apps/access/README.md) · [Descargas](https://github.com/mayas-alas/quetzal/releases/latest).
- [Project 360° en Markdown](PRODUCT-360.md) · [Sistema visual](DESIGN-SYSTEM.md) · [Alcance candidato de beta.8](beta.8.md).
- [Referencias y avisos de terceros](referencias.md).
- [Prueba de Ask en beta.7](evidence/ask-beta.7.md): denegación, permiso temporal y expiración en el laboratorio KVM.
- [Revisión técnica histórica](evidence/TECHNICAL-REVIEW.md) y [fuentes](evidence/REPOSITORY-SOURCES.md): registro congelado de beta.6, no un estado actualizado del proyecto.

## Vistas del sitio

![Project 360° en escritorio: índice lateral, presentación de Quetzal y mapa conceptual de ejecución](local/screenshots/docs-desktop.png)

<details>
<summary>Ver la documentación en móvil</summary>

<img src="local/screenshots/docs-mobile.png" alt="Project 360° en móvil con navegación por capítulos" width="390">

</details>

Capturas del sitio público en Chromium a 1440 × 960 y 390 × 844. El [panel de la aplicación](../apps/runtime/README.md#vistas-del-panel) tiene sus propias capturas. Estas imágenes viven en el repositorio y no forman parte del despliegue de Pages.

## Abrir el sitio en local

Desde una copia del repositorio, abre **[`docs/local/index.html`](local/index.html)** en el navegador. No necesitas ejecutar Quetzal, instalar Python ni tener internet. Mantén juntos los archivos de `docs/local/` para navegar también a las presentaciones en español. Los enlaces al repositorio y a las descargas sí requieren internet.

Para servir la misma exportación que usa GitHub Pages desde un directorio nuevo:

```sh
python docs/local/build.py --check --export target/docs-preview
python -m http.server --bind 127.0.0.1 --directory target/docs-preview 8080
```

Abre <http://127.0.0.1:8080/>. Para una nueva exportación, usa un nombre de directorio nuevo; el exportador no sobrescribe vistas previas.

## Mantener y publicar

`docs/` contiene Markdown; `docs/local/` agrupa el sitio, sus fuentes, datos y generador. Para modificar Project 360°, edita `local/src/` o `local/data/`; `local/data/release.json` describe el paquete publicado, mientras que `local/data/snapshot.json` conserva la revisión histórica. Desde la raíz:

```sh
python docs/local/build.py
python docs/local/build.py --check
```

El generador usa la biblioteca estándar de Python 3.9+ y actualiza `local/index.html` y `PRODUCT-360.md`. No toca el runtime, los instalables ni la configuración del host.

El [workflow de Pages](../.github/workflows/docs-pages.yml) valida los PR y publica en [gnx-lab.github.io/quetzal](https://gnx-lab.github.io/quetzal/) tras fusionar a `main`. Solo despliega las páginas públicas, el logo y los recursos visuales compartidos; no copia scripts Python, datos fuente ni anexos.
