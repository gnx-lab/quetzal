# Quetzal Runtime

Runtime ejecuta una sesión de navegador por microVM. Controla el ciclo de vida, aplica la política de salida y permite que un agente y una persona trabajen en el mismo escritorio. El anfitrión requiere **Linux x86_64 con KVM**. En Linux ARM64, macOS ARM64 y Windows x86_64 se usa el cliente, no el anfitrión.

[Instalar](#instalar-sin-conexión) · [Primera sesión](#primera-sesión) · [Compartir el escritorio](#compartir-una-sesión-con-otra-persona) · [Automatizar](#automatizar-y-revisar)

## Vistas del panel

![Panel de Runtime con la lista de sesiones y las acciones de la sesión seleccionada](../../docs/local/screenshots/app-desktop.png)

<details>
<summary>Ver el panel en móvil</summary>

<img src="../../docs/local/screenshots/app-mobile.png" alt="Panel web de Runtime en móvil, con estado y sesión seleccionada" width="390">

</details>

Capturas de beta.7 con una sesión de laboratorio. La vista móvil es el mismo panel web, no un cliente nativo.

## Primera sesión

[Instala el anfitrión sin conexión](#instalar-sin-conexión). Ten a mano la URL del panel y el token de administración, sin incluirlos en registros ni capturas. Si usas la CLI directamente en el anfitrión, usa los mismos permisos, directorio de sesiones y variables de red que el servicio systemd.

```sh
gnxbox doctor
gnxbox templates
gnxbox create envios
gnxbox start envios
gnxbox inspect envios
```

Crea `envios` solo una vez. Abre el panel web en la dirección que imprime el instalador. Usa el token del host para administrar sesiones. **Open noVNC** abre el visor por la misma dirección y puerto del panel, incluido el WebSocket. Si entras por un túnel o proxy inverso, solo necesitas reenviar el panel: conserva el `Host` público y permite el upgrade WebSocket. No hace falta reenviar un puerto por sesión. Fuera del equipo local, usa HTTPS o un túnel de confianza.

Cada sesión genera la contraseña VNC en el primer arranque. Usa **Copy VNC password** para recuperarla, o `gnxbox vnc-password envios` en una terminal privada. La autorización del visor no sustituye esa contraseña. Al conectar, **Full screen** amplía el escritorio si el navegador lo admite; puedes salir con **Esc**. El estado de la conexión permanece visible sin tapar el escritorio.

## Compartir una sesión con otra persona

**Qué recibe:** acceso interactivo al escritorio de la microVM, incluidos teclado, ratón y las páginas abiertas. Esta publicación no incluye la API de control, MCP, CDP ni contraseñas. Coordina con el agente antes de tomar el control.

1. En ambos equipos, deja `gnxbox fungi daemon` en ejecución desde el [paquete de cada plataforma](../../README.md#usar-el-paquete-sin-conexión). Verifica los ID por un canal independiente, guarda el host con el alias `oficina` en el cliente y autoriza al cliente en el perfil que publica. [Conectar dispositivos](https://fungi.rs/docs/quick-start/connect-devices). La confianza se concede al dispositivo, no a un nombre de servicio. Revisa `gnxbox fungi device trusted` y usa un perfil dedicado para limitar los equipos que pueden solicitar acceso.
2. En el host, con `envios` en ejecución y `/vnc.html` disponible, inicia la publicación en primer plano:

   ```sh
   gnxbox share-novnc envios
   ```

   El comando comprueba el puente noVNC de la sesión y publica una entrada `novnc` mediante un puerto temporal de loopback. Comunica el nombre `novnc-…` que imprime. Para elegir otro perfil del daemon usa `--fungi-dir` o `FUNGI_DIR`.
3. En el equipo autorizado, sustituye `SERVICIO` por el nombre generado y abre la URL local devuelta:

   ```sh
   gnxbox access novnc SERVICIO@oficina
   ```

   Introduce en el visor la contraseña VNC que recibiste por un canal separado. No la añadas a la URL. La sesión sigue ejecutándose en el host.
4. El cliente desconecta su puerto con `gnxbox access service close SERVICIO@oficina`. El anfitrión retira la publicación con **Ctrl+C**. Detener la microVM también termina la publicación. Si el proceso se interrumpe de forma abrupta o el daemon no responde, revisa `gnxbox fungi service list` en el perfil del host y elimina el registro temporal con `gnxbox fungi service remove SERVICIO` antes de volver a compartir.

### Cómo confirmar QUIC

El navegador habla HTTP y WebSocket con su puerto local. Fungi transporta esos datos entre dispositivos. Si el anfitrión anuncia un puerto UDP accesible, guarda su dirección directa en el cliente con `gnxbox fungi device address add oficina /ip4/<IP_DEL_HOST>/udp/<PUERTO_UDP>/quic-v1`, sustituyendo ambos valores. Con el visor conectado, consulta `gnxbox fungi connection overview --verbose` y `gnxbox fungi connection streams --verbose` y comprueba el ID y la ruta activa. La dirección guardada es una candidata: Fungi también puede elegir TCP o retransmisión. [Diagnóstico oficial](https://fungi.rs/docs/connection-diagnostics).

## Automatizar y revisar

Desde un cliente autorizado, configura la URL del host en `GNXBOX_URL` y proporciona el token mediante `GNXBOX_API_TOKEN`. Para acceder mediante un servidor de salto, `gnxbox login` admite `--ssh-jump`.

```sh
gnxbox login --url "$GNXBOX_URL" --session envios
gnxbox install-mcp codex --auto-route --dry-run
gnxbox cdp-tunnel envios --port 9222
```

Revisa la configuración y retira `--dry-run` para instalarla. El túnel CDP es una alternativa para herramientas locales. Para controlar el ciclo de vida usa `gnxbox mcp` por stdio o `POST /mcp` autenticado. El panel y los SDK de [Go](../../sdk/go/README.md) y [Python](../../sdk/python/README.md) comparten la API HTTP.

| Tarea | Comandos o rutas |
| --- | --- |
| Ver sesiones y plantillas | `gnxbox list`, `GET /health`, `GET /templates`, `GET /sessions` |
| Guardar y comparar | `gnxbox snapshot envios antes`, `gnxbox diff envios antes` |
| Recuperar el escritorio | `gnxbox restore envios antes` sustituye el disco actual por el guardado |
| Asignar dominios | `GET /routes`, `PUT /routes`, `gnxbox cdp-mcp --auto-route` |
| Revisar permisos | `/sessions/{name}/allowlist`, `/proxy-mode`, `/requests` y `/events` bajo la misma sesión |
| Revisar actividad | `GET /sessions/{name}/audit` y `GET /sessions/{name}/inspect` |
| Liberar recursos | `gnxbox stop envios` o `gnxbox serve --idle-freeze-min 15` al configurar el servidor |

## Instalar sin conexión

En Linux x86_64, prepara KVM, systemd y las herramientas del sistema antes de desconectar el servidor. [Verifica el SHA-256 externo y extrae el paquete](../../README.md#usar-el-paquete-sin-conexión). Junto a `gnxbox`, `libexec/` e `install.sh` encontrarás `host/` con `firecracker`, `vmlinux`, `rootfs.ext4`, `template.json` y `SHA256SUMS.txt`.

Desde esa carpeta ejecuta:

```sh
sudo ./install.sh
```

Puedes añadir `-y` para aceptar las confirmaciones o `--base-dir DIR` para elegir el directorio base. El instalador coloca `gnxbox` y sus auxiliares privados e invoca `gnxbox init --bundle ./host` para configurar el servicio desde archivos locales. No descarga componentes. Si falta alguno, recupera el paquete íntegro antes de repetir la instalación.

### Plantillas y sesiones existentes

Las sesiones nuevas prefieren `chromium` (Debian 13) cuando la plantilla está instalada; si no, el anfitrión usa `chrome`. `--template chrome` elige explícitamente la imagen anterior. Para cambiar de navegador, crea una sesión nueva: no conviertas los discos existentes ni restaures una captura en otro entorno. Conserva el paquete anterior para rollback y prueba la actualización con las sesiones detenidas y sus discos respaldados.

[Configuración del servicio](deploy/) · [Plantilla Chromium](templates/chromium/) · [Plantilla Chrome](templates/chrome/) · [Arquitectura](../../docs/architecture.md)
