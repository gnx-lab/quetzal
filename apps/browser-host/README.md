# Browser Host

`gnxbox` administra sesiones Chrome en microVMs Firecracker. Incluye API HTTP, interfaz web y acceso MCP. Para ejecutar las microVM se necesita Linux con KVM; el mismo binario ofrece funciones de cliente en otros sistemas.

- `src/` contiene la API, el ciclo de vida de sesiones, el aislamiento de red y el cliente del host.
- [`deploy/`](deploy/) contiene los servicios systemd y el ejemplo de `/etc/gnxbox.env`.
- [`templates/chrome/`](templates/chrome/) contiene el builder de la imagen base de Chrome y su manifiesto.

Desde la raíz, usa `cargo build --release --locked`. Para instalar un host desde insumos locales, consulta la [guía offline](../../docs/offline.md). Para el recorrido de usuario, consulta [Getting Started](../../docs/legacy/GETTING-STARTED.md).
