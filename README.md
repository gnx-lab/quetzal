# <img src="docs/quetzal.svg" width="38" alt=""> Quetzal

**Comparte la sesión, no tu equipo.** Cada tarea se ejecuta en su propio Chrome. Si el agente necesita una decisión, una persona autorizada puede entrar en ese mismo navegador y continuar con el formulario abierto.

[Presentación ejecutiva](docs/quetzal.html) · [Arquitectura interactiva](docs/architecture.html) · [Resumen técnico](docs/architecture.md)

Descarga cualquiera de las dos presentaciones HTML y ábrela sin conexión. Usa ← → para avanzar o retroceder.

| Tu objetivo | Punto de partida |
| --- | --- |
| Aislar cuentas o proyectos de Chrome | [Crear una sesión en Linux con KVM](apps/browser-host/README.md#primera-sesión) |
| Compartir el escritorio de esa microVM | [Publicar noVNC con Fungi y comprobar QUIC](apps/browser-host/README.md#compartir-una-sesión-con-otra-persona) |
| Automatizar desde tu equipo | [SDK de Python](sdk/python/README.md), [Go](sdk/go/README.md) o [MCP](apps/browser-host/README.md#automatizar-y-revisar) |
| Conectar un servicio privado por nombre | [Abrir un servicio de Fungi](apps/service-access/README.md) |

## Una intervención en dos comandos

Con una sesión `envios` activa, Fungi en ambos equipos y la confianza configurada en el host:

```sh
# Anfitrión: deja el proceso activo y comunica el nombre generado.
gnxbox share-novnc envios

# Cliente: sustituye SERVICIO por ese nombre y oficina por el alias del host.
quetzal-access novnc SERVICIO@oficina
```

Abre la URL local e introduce la contraseña VNC por separado. El anfitrión retira la publicación con Ctrl+C. La API, MCP y CDP siguen fuera de este servicio.

## Qué descargar

Para probar noVNC compartido, elige [v0.1.0-beta.1](https://github.com/mayas-alas/quetzal/releases/tag/v0.1.0-beta.1) en [Releases](https://github.com/mayas-alas/quetzal/releases). Elige el archivo de tu sistema y arquitectura y comprueba su SHA-256 con `SHA256SUMS.txt` antes de extraerlo.

- `gnxbox-*` incluye el binario de [Browser Host](apps/browser-host/README.md). En macOS y Windows puedes usarlo como cliente, no como anfitrión de microVM. El [paquete completo del host](apps/browser-host/README.md#instalar-sin-conexión) se prepara por separado.
- `quetzal-access-*` incluye [Service Access](apps/service-access/README.md) y Fungi. Puedes instalar los ejecutables sin internet. Aún debes configurar los dispositivos e iniciar el daemon.

## Desarrollo y producción

Abre una rama corta desde `main` y envía un PR. Solo un tag de versión dispara la publicación. Las nuevas betas y candidatas se publican como *pre-release*, sin reemplazar [Latest](https://github.com/mayas-alas/quetzal/releases/latest). Consulta [la guía de contribución](CONTRIBUITE.md).

## Compilar y probar

```sh
# Host. Los comandos desde la raíz siguen siendo compatibles.
cargo test --locked
cargo clippy --locked --all-targets
cargo build --release --locked

# Acceso. Crate y lockfile independientes; requiere protoc.
cargo test --locked --manifest-path apps/service-access/Cargo.toml
```

Consulta [qué verifica CI](CONTRIBUITE.md#qué-verifica-ci) antes de publicar.

## Licencia

El host está basado en [Emberbox](https://github.com/NJannasch/emberbox). Quetzal se distribuye bajo [MIT](LICENSE-MIT) o [Apache-2.0](LICENSE-APACHE). Fungi se distribuye por separado bajo Apache-2.0.
