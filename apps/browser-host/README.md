# Quetzal Browser Host

`gnxbox` ejecuta una sesión de Chrome por microVM y permite que un agente y una persona trabajen en el mismo escritorio. El host requiere Linux con KVM. El cliente de control también funciona en macOS y Windows.

## Primera sesión

En Linux x86_64, instala el binario y ejecuta `sudo gnxbox init` con acceso a internet o [instala desde archivos locales](#instalar-sin-conexión). Usa en la terminal los mismos permisos, directorio de sesiones y variables de red que en el servicio systemd.

```sh
gnxbox doctor
gnxbox templates
gnxbox create envios --template chrome
gnxbox start envios
gnxbox inspect envios
```

Crea `envios` solo una vez. Abre el panel web en la dirección que imprime el instalador. Usa el token del host para administrar sesiones. El visor noVNC usa su propia contraseña, disponible para el operador en el panel o mediante `gnxbox vnc-password envios` en una terminal privada.

## Compartir una sesión con otra persona

**Qué recibe:** acceso interactivo al escritorio de la microVM, incluidos teclado, ratón y las páginas abiertas. Esta publicación no incluye la API de control, MCP, CDP ni contraseñas. Coordina con el agente antes de tomar el control.

1. Instala Fungi v0.8.1 en ambos equipos y deja `fungi daemon` en ejecución en cada uno. En el host, el ejecutable `fungi` debe estar en `PATH`. Verifica los ID por un canal independiente, guarda el host con el alias `oficina` en el cliente y autoriza al cliente en el perfil que publica. [Conectar dispositivos](https://fungi.rs/docs/quick-start/connect-devices). La confianza se concede al dispositivo, no a un nombre de servicio. Revisa `fungi device trusted` y usa un perfil dedicado para limitar los equipos que pueden solicitar acceso.
2. En el host, con `envios` en ejecución y `/vnc.html` disponible, inicia la publicación en primer plano:

   ```sh
   gnxbox share-novnc envios
   ```

   El comando comprueba el puente noVNC de la sesión y publica una entrada `novnc` mediante un puerto temporal de loopback. Comunica el nombre `novnc-…` que imprime. Para elegir otro perfil del daemon usa `--fungi-dir` o `FUNGI_DIR`.
3. En el equipo autorizado, sustituye `SERVICIO` por el nombre generado y abre la URL local devuelta:

   ```sh
   quetzal-access novnc SERVICIO@oficina
   ```

   Introduce en el visor la contraseña VNC que recibiste por un canal separado. No la añadas a la URL. La sesión sigue ejecutándose en el host.
4. El cliente desconecta su puerto con `quetzal-access service close SERVICIO@oficina`. El anfitrión retira la publicación con **Ctrl+C**. Detener la microVM también termina la publicación. Si el proceso se interrumpe de forma abrupta o el daemon no responde, revisa `fungi service list` en el perfil del host y elimina el registro temporal con `fungi service remove SERVICIO` antes de volver a compartir.

### Cómo confirmar QUIC

El navegador habla HTTP y WebSocket con su puerto local. Fungi transporta esos datos entre dispositivos. Si el anfitrión anuncia un puerto UDP accesible, guarda su dirección directa en el cliente con `fungi device address add oficina /ip4/<IP_DEL_HOST>/udp/<PUERTO_UDP>/quic-v1`, sustituyendo ambos valores. Con el visor conectado, consulta `fungi connection overview --verbose` y `fungi connection streams --verbose` y comprueba el ID y la ruta activa. La dirección guardada es una candidata: Fungi también puede elegir TCP o retransmisión. [Diagnóstico oficial](https://fungi.rs/docs/connection-diagnostics).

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

En el equipo de preparación, usa Python 3.11+ desde la raíz del repositorio. Empaqueta una imagen limpia de Chrome, sin perfiles, credenciales ni capturas de sesiones reales.

```sh
python3 scripts/package-offline.py host --output quetzal-host-linux-x86_64.tar.gz \
  --binary ./target/release/gnxbox --firecracker ./inputs/firecracker \
  --kernel ./inputs/vmlinux --rootfs ./inputs/rootfs.ext4
```

En el servidor Linux x86_64 con KVM, systemd y herramientas del sistema preinstaladas, verifica la suma de una fuente de confianza antes de extraer el paquete:

```sh
sha256sum -c quetzal-host-linux-x86_64.tar.gz.sha256
mkdir quetzal-host
tar -xzf quetzal-host-linux-x86_64.tar.gz -C quetzal-host
cd quetzal-host
./gnxbox verify-host-bundle ./host
sudo install -m 0755 ./gnxbox /usr/local/bin/gnxbox
sudo /usr/local/bin/gnxbox init --bundle ./host
```

[Configuración del servicio](deploy/) · [Plantilla Chrome](templates/chrome/) · [Arquitectura](../../docs/architecture.md)
