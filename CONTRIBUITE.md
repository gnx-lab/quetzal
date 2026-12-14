# Contribuir a Quetzal

`main` integra los cambios revisados. Los tags identifican las entregas. Crea una rama corta por cambio, por ejemplo `feat/novnc`, `fix/timeout` o `docs/architecture`.

```sh
git fetch origin
git switch --no-track -c feat/novnc origin/main
```

Ejecuta `python scripts/ci.py check` y `python scripts/test-release-plan.py`, sube la rama con `git push -u origin HEAD` y abre un PR con `gh pr create --base main`. El merge no publica una versión.

## Qué verifica CI

El [workflow de CI](.github/workflows/ci.yml) valida cada PR en Ubuntu. El check **Release ready** exige versiones compatibles e idénticas en las dos aplicaciones, sin imponer el nombre de la rama.

| Área | Comprobación automatizada | Qué no demuestra |
| --- | --- | --- |
| Aplicaciones Rust | Tests de ambas aplicaciones y Clippy con advertencias como errores en `gnxbox` | Que arranque una microVM o se conecten dos dispositivos reales |
| SDK | `go vet`, tests de Go con `-race`, compilación de Python y creación local de un objeto de sesión | Que un servidor acepte la autenticación y cree la sesión |
| Instalación | Sintaxis Bash, verificación de un paquete de host con archivos de prueba y rechazo de insumos corruptos | Que un host sin internet pueda arrancar Chrome |
| Publicación | En [Release](.github/workflows/release.yml), tests en modo release, versiones de los binarios, lista exacta de archivos y SHA-256 | Que `gnxbox-*` incluya el entorno KVM |

La matriz de publicación cubre Linux x86_64 y ARM64, macOS ARM64 y Windows x86_64. Cada plataforma aporta un paquete `gnxbox-*` y otro `quetzal-access-*`. Los SDK y el [paquete completo del host](apps/browser-host/README.md#instalar-sin-conexión) quedan fuera de esa matriz.

## Publicar una versión

1. En un PR, alinea la versión de los dos `Cargo.toml` de `apps/` y sus lockfiles. Para una beta usa `0.1.0-beta.1`; para una candidata, `0.1.0-rc.1`. Antes de la primera estable, valida una sesión real de Chrome en Firecracker, incluida la intervención por noVNC.
2. Tras el merge, actualiza `origin/main` con `git fetch origin --tags`. Comprueba el commit aprobado y etiqueta ese commit, por ejemplo `git tag v0.1.0-beta.1 origin/main`. Publica solo ese tag con `git push origin refs/tags/v0.1.0-beta.1`.
3. [Release](.github/workflows/release.yml) comprueba que el tag coincide con Cargo y apunta al último commit de `main`, antes y después de construir los paquetes. Espera a que termine antes de fusionar otro PR. Las betas y candidatas son *pre-releases*. Solo las versiones sin sufijo actualizan **Latest**.
4. Si falla la construcción, revisa la ejecución y reinténtala en Actions. Si queda un borrador, revísalo antes de reintentar. Nunca desplaces un tag publicado: para corregir el código, prepara otra versión.

## Receta portable de CI y release

`python scripts/ci.py check` ejecuta los checks sin leer el estado de Git ni usar credenciales. Requiere Python 3.11+, Rust con Clippy, `protoc`, Go con soporte para `-race` y Bash. Cada runner nativo puede ejecutar `python scripts/ci.py release <plataforma> <archivo-fungi-oficial> target/dist`; la receta verifica el insumo de Fungi y las versiones de ambos binarios. Junta las cuatro salidas en una carpeta y ejecuta `python scripts/ci.py verify target/dist` para validar los ocho paquetes y generar `SHA256SUMS.txt`. El build y el empaquetado no suben nada ni crean tags.

Para reproducir una instalación, usa el tag de la [entrega](https://github.com/mayas-alas/quetzal/releases) y verifica `SHA256SUMS.txt`. La punta de `main` puede contener cambios aún no publicados.
