# Quetzal Access

Abre **un servicio privado concreto** en un puerto local de un dispositivo autorizado. El anfitrión publica la entrada y autoriza al cliente; el cliente usa la dirección local que recibe. No es una VPN de dispositivo, no publica todo el anfitrión y no cambia la política de salida de una microVM.

| Quiero abrir… | Recorrido |
| --- | --- |
| El escritorio de una sesión en ejecución | [Compartir el visor de Quetzal](#abrir-una-sesión-novnc-de-quetzal). El token de administración se queda en el anfitrión. |
| Una aplicación HTTP que ya existe | [Publicar una entrada HTTP](#abrir-otro-servicio-de-fungi). No requiere Runtime ni KVM. |
| Un servicio desde otra red | [Preparar y comprobar la ruta activa](#otra-red-con-clientes-fungi). La receta no sustituye una prueba entre dos redes físicas. |

Usa los comandos tal como aparecen en esta guía. Los detalles de implementación y los nombres de dependencias se documentan en [referencias técnicas](../../docs/referencias.md).

## Conectar dos dispositivos

En cada dispositivo [verifica y extrae el paquete](../../README.md#usar-el-paquete-sin-conexión) y deja `gnxbox fungi daemon` en ejecución. Desde la carpeta extraída, escribe `./gnxbox` o `.\gnxbox.exe` en PowerShell en lugar de `gnxbox`. Verifica los ID de ambos pares por un canal de confianza. Sigue la [guía oficial de conexión](https://fungi.rs/docs/quick-start/connect-devices) usando `gnxbox fungi` como prefijo de los comandos de Fungi para guardar el host como `nas` en el cliente y autorizar al cliente **en el host que publica**. No hace falta conceder acceso en ambas direcciones. `gnxbox access device discover` solo descubre dispositivos en la LAN; no los guarda ni los autoriza.

Fungi decide el transporte. Una dirección directa con formato `/ip4/<IP_DEL_HOST>/udp/<PUERTO_UDP>/quic-v1` permite intentar QUIC. Comprueba el transporte activo con `gnxbox fungi connection overview --verbose`. [Configurar la ruta y verificar el enlace](../runtime/README.md#cómo-confirmar-quic).

## Abrir una sesión noVNC de Quetzal

En el host, con la sesión activa, ejecuta `gnxbox share-novnc <SESSION> [--fungi-dir <DIR>]`. Deja el comando en primer plano y copia el nombre de servicio que genera. Solo comparte el puente noVNC de esa sesión, sin publicar credenciales VNC ni los servicios API, MCP o CDP.

En el cliente, sustituye `SERVICE` por ese nombre y `nas` por el alias o ID guardado del host:

```sh
gnxbox access novnc SERVICE@nas
```

Abre en el navegador la única línea que imprime el comando, por ejemplo `http://127.0.0.1:6080/vnc.html` o `http://[::1]:6080/vnc.html`. Para solicitar un puerto concreto, usa `gnxbox access novnc SERVICE@nas --local-port 6080`. El comando solicita la entrada `novnc` y solo muestra la URL si Fungi devuelve una dirección de loopback válida para esa entrada.

El daemon mantiene el acceso local al terminar el comando. Para desconectarlo, ejecuta `gnxbox access service close SERVICE@nas`. Para retirar la publicación, pulsa `Ctrl+C` en el host.

## Abrir otro servicio de Fungi

1. En `nas`, inicia tu aplicación en loopback, por ejemplo `127.0.0.1:8080`. Guarda este ejemplo como `panel.fungi.md` y publícalo con `gnxbox fungi service apply panel ./panel.fungi.md --start`:

   ```markdown
   ---
   fungi: service/v1
   id: panel
   publish:
     web:
       tcp:
         port: 8080
       client:
         kind: web
   ---
   ```

2. En el equipo cliente, ejecuta:

   ```sh
   gnxbox access status
   gnxbox access device discover
   gnxbox access device list
   gnxbox access service list nas
   gnxbox access service open panel@nas --entry web
   gnxbox access service accesses
   gnxbox access service close panel@nas
   ```

`service open` imprime el nombre de cada entrada y su dirección TCP local, separados por un tabulador. Para una aplicación HTTP, abre `http://` seguido de la dirección. `service close` desconecta el acceso local, pero conserva las preferencias guardadas de Fungi. Para eliminarlas usa `gnxbox fungi`.

## Otra red con clientes Fungi

**Caso:** un equipo Linux en la oficina aloja una aplicación HTTP en `127.0.0.1:8080`; un operador en otra red abre solo esa aplicación desde Windows. El host puede ser un equipo sin Runtime: se publica el servicio de Fungi, no el anfitrión ni la API de Quetzal.

1. En el host usa `gnxbox fungi` si ya tienes Quetzal, o el [CLI oficial de Fungi](https://fungi.rs/docs/install) si solo necesitas conectividad. En Windows puedes usar el cliente de Quetzal o el [binario Windows x86_64 de Fungi v0.8.1](https://github.com/enbop/fungi/releases/tag/v0.8.1). Inicia un daemon por equipo. Guarda sus identidades verificadas y da confianza al operador **en el equipo que publica**.
2. Aplica en la oficina el `panel.fungi.md` de la sección anterior. Para el caso entre redes, usa una dirección directa alcanzable o configura un [relay Fungi](https://fungi.rs/docs/self-hosted-relay) si no hay ruta entre pares. El descubrimiento mDNS no sustituye esta configuración. No expongas el puerto HTTP de la aplicación.
3. Con el cliente Fungi nativo ejecuta `fungi service connect panel@nas web`. Con Quetzal, el equivalente es `gnxbox access service open panel@nas --entry web`. Abre la dirección loopback que devuelve el cliente.
4. Comprueba la ruta activa mientras se usa el servicio: `fungi connection overview --verbose` y `fungi connection streams --verbose`. Una dirección configurada no prueba el transporte activo. Prueba también el rechazo antes de autorizar y la retirada al finalizar.

**Evidencia de referencia:** cliente Fungi nativo para Windows y publicador Linux/WSL con identidades distintas: rechazo sin confianza, HTTP 200 con QUIC directo y pérdida de acceso tras retirar la receta. La prueba usó el enlace virtual de un solo anfitrión físico; no valida dos redes de internet ni un relay. Para aceptar el caso remoto, repite con dos redes físicas y registra la ruta activa y la retirada.

**Android ARM64:** [Fungi v0.8.1](https://github.com/enbop/fungi/releases/tag/v0.8.1) publica `fungi-android-aarch64.tar.gz`; [su build Android](https://github.com/enbop/fungi/blob/v0.8.1/.github/workflows/android-release.yml) empaqueta el ejecutable del CLI como `libfungi.so`, no como APK. Es una base para un piloto con el cliente upstream: verificar que el daemon se mantiene activo, que el navegador del teléfono alcanza el puerto local y que la apertura, reconexión y retirada funcionan entre Wi‑Fi y datos móviles. Quetzal no distribuye un cliente Android ni certifica ese flujo. No hace falta portar el Runtime ni escribir otro transporte para probarlo.

## Probar el cliente

Requiere Rust estable y `protoc` (o `PROTOC` apuntando al ejecutable). Desde la raíz de Quetzal:

```sh
cargo test --locked --manifest-path apps/access/Cargo.toml
```

El cliente usa el perfil estable `~/.fungi` por defecto. Usa `--fungi-dir` o `FUNGI_DIR` para indicar otro perfil. `gnxbox access` solo se conecta al daemon local por loopback; no lo inicia ni modifica la red de las microVM.
