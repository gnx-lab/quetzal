# <img src="docs/quetzal.svg" width="38" alt=""> Quetzal

Quetzal da a un equipo el control sobre dónde actúa un agente, a qué destinos se conecta y quién puede intervenir. Su capacidad de ejecución actual son sesiones web en microVMs aisladas. El acceso privado permite intervenir en ese escritorio o abrir otro servicio autorizado, sin publicar la API de control.

[Ejemplo de uso](docs/quetzal.html) · [Arquitectura interactiva](docs/architecture.html) · [Resumen técnico](docs/architecture.md)

Descarga cualquiera de las dos presentaciones HTML y ábrela sin conexión. Usa ← → para avanzar o retroceder.

| Tu objetivo | Punto de partida |
| --- | --- |
| Aislar cuentas o proyectos web | [Crear una sesión en Linux con KVM](apps/runtime/README.md#primera-sesión) |
| Compartir el escritorio de esa microVM | [Publicar noVNC con Fungi y comprobar QUIC](apps/runtime/README.md#compartir-una-sesión-con-otra-persona) |
| Automatizar desde tu equipo | [SDK de Python](sdk/python/README.md), [Go](sdk/go/README.md) o [MCP](apps/runtime/README.md#automatizar-y-revisar) |
| Conectar un servicio privado por nombre | [Abrir un servicio de Fungi](apps/access/README.md) |

## Usar el paquete sin conexión

[Construye el instalable localmente](CONTRIBUITE.md#construir-los-paquetes) o usa un paquete ya verificado de [Releases](https://github.com/mayas-alas/quetzal/releases). No necesitas GitHub Actions para construir, verificar ni instalar.

1. Elige un solo archivo `gnxbox-vVERSION-PLATFORM.tar.gz` para `linux-x86_64`, `linux-arm64` o `macos-arm64`, o `gnxbox-vVERSION-windows-x86_64.zip` para Windows.
2. Antes de extraerlo, compara su SHA-256 con el archivo `ARCHIVO.sha256` de la misma ejecución, obtenido de una fuente de confianza. Usa `sha256sum -c ARCHIVO.sha256` en Linux, `shasum -a 256 -c ARCHIVO.sha256` en macOS o `Get-FileHash ARCHIVO -Algorithm SHA256` en PowerShell. Si difiere, detente.
3. Extrae todo y abre una terminal en la carpeta de `gnxbox`. Prueba `./gnxbox --help` o `.\gnxbox.exe --help` en Windows. Usa ese prefijo en los ejemplos que empiezan por `gnxbox`. Conserva al lado `libexec/`, con los auxiliares privados `quetzal-access` y `fungi` (con `.exe` en Windows) y `libexec/SHA256SUMS.txt`. Si falta un componente, vuelve a extraer el paquete verificado: el programa no lo descarga.

| Paquete | Qué funciona sin descargar componentes en destino |
| --- | --- |
| Linux x86_64 | Cliente y [anfitrión KVM](apps/runtime/README.md#instalar-sin-conexión). Incluye Firecracker, kernel, imagen de Chromium e `install.sh`; requiere KVM y herramientas del sistema preinstaladas. |
| Linux ARM64, macOS ARM64 y Windows x86_64 | Cliente de control y acceso a Fungi, con los auxiliares incluidos. No alojan una microVM ni incluyen su imagen. |

En `v0.1.0-beta.3` los clientes ocupan entre 17,6 y 19,4 MiB; el paquete con la microVM ocupa 562,6 MiB. Instalar sin internet no vuelve offline un sitio público ni sustituye la conexión entre pares de Fungi.

## Componentes

- `apps/runtime/`: ejecución de sesiones, políticas, API, MCP y panel.
- `apps/access/`: acceso privado entre dispositivos mediante Fungi.
- `sdk/`: clientes reutilizables de la API en Go y Python.
- [`workflows/`](workflows/README.md): integraciones operativas agrupadas por dominio y capacidad.
- `scripts/`: preparación, instalación y empaquetado local.

## Compartir una sesión

Con una sesión `envios` activa, `gnxbox fungi daemon` en ejecución en ambos equipos y [los dispositivos autorizados](apps/access/README.md#conectar-dos-dispositivos):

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
cargo test --locked --manifest-path apps/access/Cargo.toml
```

Consulta [qué verificar](CONTRIBUITE.md#qué-verifica-ci) antes de distribuir.

## Licencia

El host está basado en [Emberbox](https://github.com/NJannasch/emberbox). Quetzal se distribuye bajo [MIT](LICENSE-MIT) o [Apache-2.0](LICENSE-APACHE). El paquete incluye Fungi bajo Apache-2.0 y los avisos de licencia del visor noVNC.
