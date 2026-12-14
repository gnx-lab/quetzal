# Quetzal Access

Un cliente Rust para abrir un servicio privado de otro dispositivo como un puerto local. Usa el cliente gRPC de [Fungi v0.8.1](https://github.com/enbop/fungi/releases/tag/v0.8.1), fijado por revisión de Git. No trae una copia de Fungi al repo ni reimplementa descubrimiento, identidad, autorización ni túneles. El cliente oficial de Fungi (CLI o app compatible) se puede seguir usando con el mismo daemon y perfil.

## Conectar dos dispositivos

Instala Fungi v0.8.1 en ambos dispositivos y arranca el daemon en cada uno. Verifica los ID de ambos pares por un canal de confianza. Sigue la [guía oficial de conexión](https://fungi.rs/docs/quick-start/connect-devices) para guardar el host como `nas` en el cliente y autorizar al cliente **en el host que publica**. No hace falta conceder acceso en ambas direcciones. `quetzal-access device discover` solo descubre dispositivos en la LAN; no los guarda ni los autoriza.

Fungi decide el transporte. Una dirección directa con formato `/ip4/<IP_DEL_HOST>/udp/<PUERTO_UDP>/quic-v1` permite intentar QUIC. Comprueba el transporte activo con `fungi connection overview --verbose`. [Configurar la ruta y verificar el enlace](../browser-host/README.md#cómo-confirmar-quic).

## Abrir una sesión noVNC de Quetzal

En el host, con la sesión activa, ejecuta `gnxbox share-novnc <SESSION> [--fungi-dir <DIR>]`. Deja el comando en primer plano y copia el nombre de servicio que genera. Solo comparte el puente noVNC de esa sesión, sin publicar credenciales VNC ni los servicios API, MCP o CDP.

En el cliente, sustituye `SERVICE` por ese nombre y `nas` por el alias o ID guardado del host:

```sh
quetzal-access novnc SERVICE@nas
```

Abre en el navegador la única línea que imprime el comando, por ejemplo `http://127.0.0.1:6080/vnc.html` o `http://[::1]:6080/vnc.html`. Para solicitar un puerto concreto, usa `quetzal-access novnc SERVICE@nas --local-port 6080`. El comando solicita la entrada `novnc` y solo muestra la URL si Fungi devuelve una dirección de loopback válida para esa entrada.

El daemon mantiene el acceso local al terminar el comando. Para desconectarlo, ejecuta `quetzal-access service close SERVICE@nas`. Para retirar la publicación, pulsa `Ctrl+C` en el host.

## Abrir otro servicio de Fungi

1. En `nas`, inicia tu aplicación en loopback, por ejemplo `127.0.0.1:8080`. Guarda este ejemplo como `panel.fungi.md` y publícalo con `fungi service apply panel ./panel.fungi.md --start`:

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
   quetzal-access status
   quetzal-access device discover
   quetzal-access device list
   quetzal-access service list nas
   quetzal-access service open panel@nas --entry web
   quetzal-access service accesses
   quetzal-access service close panel@nas
   ```

`service open` imprime el nombre de cada entrada y su dirección TCP local, separados por un tabulador. Para una aplicación HTTP, abre `http://` seguido de la dirección. `service close` desconecta el acceso local, pero conserva las preferencias guardadas de Fungi. Para eliminarlas usa la CLI oficial.

## Compilar

Requiere Rust estable y `protoc` en el `PATH` (o `PROTOC` apuntando al ejecutable). Desde la raíz de Quetzal:

```sh
cargo test --locked --manifest-path apps/service-access/Cargo.toml
cargo install --locked --path apps/service-access
```

El cliente usa el perfil estable `~/.fungi` por defecto. Usa `--fungi-dir` o `FUNGI_DIR` para indicar otro perfil. Quetzal Access solo se conecta al daemon local por loopback; no lo inicia ni modifica la red de las microVM.
