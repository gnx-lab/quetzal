# Servicios privados con gnxbox access

`gnxbox access` abre un servicio remoto en un puerto local. Usa gRPC para comunicarse con el daemon de Fungi, que gestiona identidad, permisos y transporte.

## Conectar dos dispositivos

En cada dispositivo [verifica y extrae el paquete](../../README.md#usar-el-paquete-sin-conexión) y deja `gnxbox fungi daemon` en ejecución. Desde la carpeta extraída, escribe `./gnxbox` o `.\gnxbox.exe` en PowerShell en lugar de `gnxbox`. Verifica los ID de ambos pares por un canal de confianza. Sigue la [guía oficial de conexión](https://fungi.rs/docs/quick-start/connect-devices) usando `gnxbox fungi` como prefijo de los comandos de Fungi para guardar el host como `nas` en el cliente y autorizar al cliente **en el host que publica**. No hace falta conceder acceso en ambas direcciones. `gnxbox access device discover` solo descubre dispositivos en la LAN; no los guarda ni los autoriza.

Fungi decide el transporte. Una dirección directa con formato `/ip4/<IP_DEL_HOST>/udp/<PUERTO_UDP>/quic-v1` permite intentar QUIC. Comprueba el transporte activo con `gnxbox fungi connection overview --verbose`. [Configurar la ruta y verificar el enlace](../browser-host/README.md#cómo-confirmar-quic).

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

## Probar el cliente

Requiere Rust estable y `protoc` (o `PROTOC` apuntando al ejecutable). Desde la raíz de Quetzal:

```sh
cargo test --locked --manifest-path apps/service-access/Cargo.toml
```

El cliente usa el perfil estable `~/.fungi` por defecto. Usa `--fungi-dir` o `FUNGI_DIR` para indicar otro perfil. `gnxbox access` solo se conecta al daemon local por loopback; no lo inicia ni modifica la red de las microVM.
