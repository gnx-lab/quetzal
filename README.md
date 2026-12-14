# Quetzal

Quetzal reúne un host de navegador aislado y una herramienta para acceder a servicios privados de tus dispositivos. Se construyen, instalan y ejecutan por separado.

| Directorio | Responsabilidad |
| --- | --- |
| [`apps/browser-host/`](apps/browser-host/README.md) | `gnxbox`: sesiones Chrome en Firecracker, API HTTP, Web UI y MCP. El host de microVM requiere Linux con KVM. |
| [`apps/service-access/`](apps/service-access/README.md) | `quetzal-access`: abre `servicio@dispositivo` mediante el daemon local de Fungi. No necesita KVM ni modifica el egreso de las microVM. |
| [`sdk/go/`](sdk/go/README.md), [`sdk/python/`](sdk/python/README.md) | SDKs para la API HTTP de `gnxbox`, no para Fungi. |
| [`scripts/`](scripts/) | Entradas de instalación y empaquetado que combinan los artefactos preparados. |

## Desarrollo y producción

Desarrolla desde la rama de la próxima versión; `main` recibe los merges automáticos y las releases se construyen desde ahí. Para producción, instala desde [Latest](https://github.com/mayas-alas/quetzal/releases/latest) o fija un tag. Consulta [la guía de contribución](CONTRIBUITE.md) para clonar y promover una versión.

## Compilar y probar

```sh
# Host. Los comandos desde la raíz siguen siendo compatibles.
cargo test --locked
cargo clippy --locked --all-targets
cargo build --release --locked

# Acceso. Crate y lockfile independientes; requiere protoc.
cargo test --locked --manifest-path apps/service-access/Cargo.toml
```

El [workflow de Releases](.github/workflows/release.yml) publica los binarios `gnxbox` para Linux x86_64 y ARM64, macOS ARM64 y Windows x86_64. Desde `v0.0.2-beta`, también publica `quetzal-access-*` con Fungi incluido para instalación offline. El bundle KVM `quetzal-host-*` todavía se prepara por separado siguiendo la [guía offline](docs/offline.md).

Consulta [Arquitectura](docs/architecture.md) para los límites entre componentes y [Naming](docs/naming.md) para la decisión de nombres y la migración del SDK Go.

## Licencia

El host está basado en [Emberbox](https://github.com/NJannasch/emberbox). Quetzal se distribuye bajo [MIT](LICENSE-MIT) o [Apache-2.0](LICENSE-APACHE). Fungi se distribuye por separado bajo Apache-2.0.
