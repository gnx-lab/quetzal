# Quetzal

Quetzal contiene `gnxbox`, un binario Rust que administra sesiones de Chrome en microVMs Firecracker. El host de microVMs requiere Linux con KVM. El mismo binario ofrece una CLI cliente, además de la API HTTP, la interfaz web y las integraciones MCP del servicio. `go/` y `python/` contienen clientes para la API.

## Compilar y probar

```sh
cargo test --locked
cargo clippy --locked --all-targets
cargo build --release --locked
```

La guía de uso está en [Getting Started](docs/legacy/GETTING-STARTED.md). Para el despliegue, `deploy/gnxbox.env.example` documenta las variables que los servicios systemd leen de `/etc/gnxbox.env`.

El [flujo de Releases](.github/workflows/release.yml) se activa con tags `v*` y empaqueta los binarios de Linux x86_64 y ARM64, macOS ARM64 y Windows x86_64 con checksums SHA-256. La primera versión es `v0.0.1-beta`: `beta` forma parte del nombre, pero GitHub la publicará como `Latest`, sin la marca `Pre-release`, para que el instalador la encuentre.

## `libs/`

`libs/` queda reservado para una integración futura y no se ignora en Git. No forma parte del build ni de los artefactos binarios de `gnxbox`.

## Licencia

Basado en [Emberbox](https://github.com/NJannasch/emberbox). Se distribuye bajo [MIT](LICENSE-MIT) o [Apache-2.0](LICENSE-APACHE).
