# Quetzal Access

Un cliente Rust para abrir un servicio privado de otro dispositivo como un puerto local. Usa el cliente gRPC de [Fungi v0.8.1](https://github.com/enbop/fungi/releases/tag/v0.8.1), fijado por revisión de Git. No trae una copia de Fungi al repo ni reimplementa descubrimiento, identidad, autorización ni túneles. El cliente oficial de Fungi (CLI o app compatible) se puede seguir usando con el mismo daemon y perfil.

## Dos dispositivos, un servicio

1. Instala Fungi v0.8.1 en ambos dispositivos y arranca el daemon en cada uno. Sigue la [guía oficial de conexión](https://fungi.rs/docs/quick-start/connect-devices) para guardar el host como `nas` en tu equipo, y para autorizar a tu equipo **en el host que publica**, después de verificar su ID. No es necesario autorizar el acceso en ambas direcciones.
2. En `nas`, inicia tu aplicación en loopback, por ejemplo `127.0.0.1:8080`. Guarda este ejemplo como `panel.fungi.md` y publícalo con `fungi service apply panel ./panel.fungi.md --start`:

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

3. En el equipo cliente, ejecuta:

   ```sh
   quetzal-access status
   quetzal-access device discover
   quetzal-access device list
   quetzal-access service list nas
   quetzal-access service open panel@nas --entry web
   quetzal-access service accesses
   quetzal-access service close panel@nas
   ```

`open` imprime el endpoint TCP local; para una aplicación HTTP, abre `http://` seguido de la dirección impresa. El daemon mantiene el listener después de que el comando termine. `close` lo desconecta, pero conserva las preferencias guardadas de Fungi. Para eliminarlas usa la CLI oficial. Quetzal Access no inicia daemons ni concede confianza; el onboarding, publicación y revocación siguen en Fungi. El modo de conexión (QUIC, TCP o relay) lo decide Fungi; `fungi connection overview --verbose` permite inspeccionar el camino real.

## Compilar

Requiere Rust estable y `protoc` en el `PATH` (o `PROTOC` apuntando al ejecutable). Desde la raíz de Quetzal:

```sh
cargo test --locked --manifest-path apps/service-access/Cargo.toml
cargo install --locked --path apps/service-access
```

El cliente usa el perfil estable `~/.fungi` por defecto. Usa `--fungi-dir` o `FUNGI_DIR` para indicar otro perfil; solo se conecta al daemon local por loopback. Este crate es independiente de `gnxbox`; no modifica la red de las microVM ni se empaqueta en las releases de `gnxbox`.
