# <img src="docs/quetzal.svg" width="38" alt=""> Quetzal

Quetzal ejecuta cada sesión de Chrome en una microVM. Una persona autorizada puede usar noVNC para intervenir en el escritorio donde trabaja el agente.

[Ejemplo de uso](docs/quetzal.html) · [Arquitectura interactiva](docs/architecture.html) · [Resumen técnico](docs/architecture.md)

Descarga cualquiera de las dos presentaciones HTML y ábrela sin conexión. Usa ← → para avanzar o retroceder.

| Tu objetivo | Punto de partida |
| --- | --- |
| Aislar cuentas o proyectos de Chrome | [Crear una sesión en Linux con KVM](apps/browser-host/README.md#primera-sesión) |
| Compartir el escritorio de esa microVM | [Publicar noVNC con Fungi y comprobar QUIC](apps/browser-host/README.md#compartir-una-sesión-con-otra-persona) |
| Automatizar desde tu equipo | [SDK de Python](sdk/python/README.md), [Go](sdk/go/README.md) o [MCP](apps/browser-host/README.md#automatizar-y-revisar) |
| Conectar un servicio privado por nombre | [Abrir un servicio de Fungi](apps/service-access/README.md) |

## Usar el paquete sin conexión

[Construye el instalable localmente](CONTRIBUITE.md#construir-los-paquetes) o usa un paquete ya verificado de [Releases](https://github.com/mayas-alas/quetzal/releases). No necesitas GitHub Actions para construir, verificar ni instalar.

1. Elige un solo archivo `gnxbox-vVERSION-PLATFORM.tar.gz` para `linux-x86_64`, `linux-arm64` o `macos-arm64`, o `gnxbox-vVERSION-windows-x86_64.zip` para Windows.
2. Antes de extraerlo, compara su SHA-256 con el archivo `ARCHIVO.sha256` de la misma ejecución, obtenido de una fuente de confianza. Usa `sha256sum -c ARCHIVO.sha256` en Linux, `shasum -a 256 -c ARCHIVO.sha256` en macOS o `Get-FileHash ARCHIVO -Algorithm SHA256` en PowerShell. Si difiere, detente.
3. Extrae todo y abre una terminal en la carpeta de `gnxbox`. Prueba `./gnxbox --help` o `.\gnxbox.exe --help` en Windows. Usa ese prefijo en los ejemplos que empiezan por `gnxbox`. Conserva al lado `libexec/`, con los auxiliares privados `quetzal-access` y `fungi` (con `.exe` en Windows) y `libexec/SHA256SUMS.txt`. Si falta un componente, vuelve a extraer el paquete verificado: el programa no lo descarga.

| Paquete | Qué funciona sin descargar componentes en destino |
| --- | --- |
| Linux x86_64 | Cliente y [anfitrión KVM](apps/browser-host/README.md#instalar-sin-conexión). Incluye Firecracker, kernel, imagen de Chrome e `install.sh`; requiere KVM y herramientas del sistema preinstaladas. |
| Linux ARM64, macOS ARM64 y Windows x86_64 | Cliente de control y acceso a Fungi, con los auxiliares incluidos. No alojan una microVM ni incluyen su imagen. |

En `v0.1.0-beta.3` los clientes ocupan entre 17,6 y 19,4 MiB; el paquete con la microVM ocupa 562,6 MiB. Instalar sin internet no vuelve offline un sitio público ni sustituye la conexión entre pares de Fungi.

## Compartir una sesión

Con una sesión `envios` activa, `gnxbox fungi daemon` en ejecución en ambos equipos y [los dispositivos autorizados](apps/service-access/README.md#conectar-dos-dispositivos):

```sh
# Anfitrión: deja el proceso activo y comunica el nombre generado.
gnxbox share-novnc envios

# Cliente: sustituye SERVICIO por ese nombre y oficina por el alias del host.
gnxbox access novnc SERVICIO@oficina
```

Abre la URL local e introduce la contraseña VNC por separado. El anfitrión retira la publicación con Ctrl+C. La API, MCP y CDP siguen fuera de este servicio.

## Compilar y probar

```sh
# Host. Los comandos desde la raíz siguen siendo compatibles.
cargo test --locked
cargo clippy --locked --all-targets
cargo build --release --locked

# Acceso. Crate y lockfile independientes; requiere protoc.
cargo test --locked --manifest-path apps/service-access/Cargo.toml
```

Consulta [qué verificar](CONTRIBUITE.md#qué-verifica-ci) antes de distribuir.

## Licencia

El host está basado en [Emberbox](https://github.com/NJannasch/emberbox). Quetzal se distribuye bajo [MIT](LICENSE-MIT) o [Apache-2.0](LICENSE-APACHE). El paquete incluye Fungi bajo Apache-2.0.
