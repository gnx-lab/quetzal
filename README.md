# <img src="docs/local/logo.png" width="38" alt=""> Quetzal

**Ejecuta tareas web en entornos separados sin ceder el control.** Cada sesión tiene su propia microVM, disco y política de salida. El agente trabaja por API, MCP o CDP; un operador autorizado puede intervenir en el mismo escritorio sin reiniciar la tarea.

[Releases de Quetzal en GNX Lab](https://github.com/gnx-lab/quetzal/releases) · [Recorrido visual](https://gnx-lab.github.io/quetzal/) · [Documentación](docs/README.md) · [Contribuir](CONTRIBUITE.md)

![Panel de Quetzal en escritorio, con la lista de sesiones junto al detalle de la sesión seleccionada](docs/local/screenshots/app-desktop.png)

*Panel de Quetzal en una instalación de prueba de beta.7.* [Vista móvil del panel](docs/local/screenshots/app-mobile.png) · [Vistas de la documentación](docs/README.md#vistas-del-sitio)

## Empieza por tu objetivo

| Si quieres… | Sigue este recorrido |
| --- | --- |
| Alojar una sesión y abrir su escritorio | [Instala el anfitrión](apps/runtime/README.md#instalar-sin-conexión) y crea tu [primera sesión](apps/runtime/README.md#primera-sesión). El anfitrión requiere Linux x86_64 con KVM. |
| Operar un anfitrión que ya existe | Usa el paquete cliente de tu sistema y [conéctate a la API](apps/runtime/README.md#automatizar-y-revisar). No necesitas KVM en el cliente. |
| Dar acceso a otra persona, sin compartir la API | [Comparte solo el escritorio](apps/runtime/README.md#compartir-una-sesión-con-otra-persona) con un dispositivo autorizado, y retira el acceso sin detener la tarea. |
| Conectar una aplicación privada sin usar microVM | Configura [Access](apps/access/README.md#conectar-dos-dispositivos). Publica una entrada de servicio, no un equipo ni una subred completos. |
| Integrar Quetzal en tus herramientas | Usa el [SDK de Python](sdk/python/README.md), el [SDK de Go](sdk/go/README.md) o el [MCP de control](apps/runtime/README.md#automatizar-y-revisar). |

## Usar el paquete sin conexión

| Paquete | Qué puede hacer |
| --- | --- |
| Linux x86_64 (`.tar.gz`) | Anfitrión y cliente. Incluye la imagen de navegador, el entorno de microVM y `install.sh`; el equipo debe tener KVM, systemd y las herramientas del sistema preparadas. |
| Linux ARM64 (`.tar.gz`) y Windows x86_64 (`.zip`) | Cliente de control y acceso privado. No alojan sesiones ni incluyen su imagen. |

Este fork no entrega para macOS por ahora. [Contrato de distribución y B3](docs/local/architecture.html#gnx-lab-delivery).

1. Cuando haya una entrega del fork en [GNX Lab Releases](https://github.com/gnx-lab/quetzal/releases), descarga `gnxbox-vVERSION-PLATFORM` para tu sistema y su archivo `.sha256`. Verifica el hash de una fuente de confianza **antes** de extraer. Si no coincide, detente.
   - Linux: `sha256sum -c ARCHIVO.sha256`.
   - Windows (PowerShell): `Get-FileHash ARCHIVO -Algorithm SHA256` y compara con el archivo `.sha256`.
2. Extrae el paquete completo. `./gnxbox --help` o `.\gnxbox.exe --help` en PowerShell comprueban el punto de entrada. Mantén `libexec/` junto al ejecutable.
3. Solo para el anfitrión: sigue la [guía de instalación](apps/runtime/README.md#instalar-sin-conexión) y abre el panel en la URL que imprime el instalador.

Instalar sin descargar componentes en destino no vuelve offline un sitio web externo ni sustituye la conectividad entre dispositivos autorizados. También puedes [construir los paquetes](CONTRIBUITE.md#construir-los-paquetes) sin depender de GitHub Actions.

## Responsabilidades

| Componente | Se encarga de | No se encarga de |
| --- | --- | --- |
| [Runtime](apps/runtime/README.md) | Sesiones, política de salida, API, MCP y panel | Dar acceso a todo el host a un operador del escritorio |
| [Access](apps/access/README.md) | Abrir servicios publicados para dispositivos autorizados | Cambiar la política de salida de una sesión |
| [SDK](sdk/python/README.md) y [workflows](workflows/README.md) | Operar la API y orquestar decisiones | Imponer una segunda frontera de seguridad |
| [Documentación](docs/README.md) | Guías, arquitectura y evidencia de aceptación | Instalar o ejecutar el producto. El sitio se despliega por separado |

Para revisar el alcance de las pruebas, consulta las [decisiones de arquitectura](docs/architecture.md), la [prueba de Ask en beta.7](docs/evidence/ask-beta.7.md) y el [mapa de beta.8](docs/beta.8.md).

## Desarrollo

Usa el [flujo de contribución](CONTRIBUITE.md) para abrir un PR. Antes de distribuir, consulta [qué verifica CI](CONTRIBUITE.md#qué-verifica-ci) y [qué debe pasar en un anfitrión real](CONTRIBUITE.md#aceptación-del-visor-antes-de-mover-latest).

## Licencia

[MIT](LICENSE-MIT) o [Apache-2.0](LICENSE-APACHE). Consulta las [referencias y avisos de terceros](docs/referencias.md).
