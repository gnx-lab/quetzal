# Contribuir a Quetzal

`main` integra los cambios revisados. Los tags identifican las entregas. Crea una rama corta por cambio, por ejemplo `feat/novnc`, `fix/timeout` o `docs/architecture`.

```sh
git fetch origin
git switch --no-track -c feat/novnc origin/main
```

Ejecuta los checks locales antes de abrir un PR a `main`. Fusionar o subir un tag no publica archivos por sí solo.

## Qué verifica CI

`python scripts/package.py version` comprueba que ambos crates tienen la misma versión. En local, ejecuta `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` y `cargo test --locked --manifest-path apps/access/Cargo.toml`. Para el smoke del formato de paquete, compila `gnxbox` y ejecuta `python scripts/package.py smoke RUTA_DEL_BINARIO`.

El [workflow de CI](.github/workflows/ci.yml) ejecuta estas comprobaciones por PR en Ubuntu en el check **Release ready**, además de los checks de SDK y sintaxis. No construye ni publica entregas.

| Área | Comprobación automatizada | Qué no demuestra |
| --- | --- | --- |
| Aplicaciones Rust | Tests de ambas aplicaciones y Clippy con advertencias como errores en `gnxbox` | Que arranque una microVM o se conecten dos dispositivos reales |
| SDK | `go vet`, tests de Go con `-race`, compilación de Python y creación local de un objeto de sesión | Que un servidor acepte la autenticación y cree la sesión |
| Instalación | Sintaxis Bash, verificación de un paquete de host con archivos de prueba y rechazo de insumos corruptos | Que un host sin internet pueda arrancar Chrome |

## Construir los paquetes

La receta principal corre en una máquina nativa por plataforma, sin Actions. Prepara Rust, Python 3.11+, `protoc`, el archivo oficial de Fungi para la plataforma y la caché de Cargo. Si aún no tienes la caché, usa una máquina con acceso a las fuentes o importa una caché preparada:

```sh
cargo fetch --locked
cargo fetch --locked --manifest-path apps/access/Cargo.toml
```

Para **Linux x86_64**, prepara la imagen limpia y sus insumos en un equipo conectado con `debootstrap`, `debian-archive-keyring`, `ca-certificates`, `curl`, `xz-utils` y `e2fsprogs`. El script prepara Debian 13 y Chromium por defecto. Conserva el directorio y su manifiesto para reutilizarlos; nunca uses discos de sesiones reales.

```sh
sudo bash scripts/prepare-host.sh DIR
python scripts/package.py build linux-x86_64 FUNGI_ARCHIVE OUTPUT --host-dir DIR
python scripts/package.py verify OUTPUT --platform linux-x86_64
```

Para reproducir un entorno anterior, `sudo bash scripts/prepare-host.sh DIR chrome` conserva la receta de Google Chrome. No mezcles plantillas ni versiones de una misma plataforma en el directorio de salida.

Para Linux ARM64, macOS ARM64 o Windows x86_64, usa el comando `build` con su plataforma y omite `--host-dir`: producen clientes sin KVM. `build` usa Cargo con `--locked --offline`, no descarga insumos y falla si falta alguno.

Para distribuir la matriz, reúne los cuatro archivos y sus `.sha256` en una carpeta nueva y ejecuta `python scripts/package.py verify CARPETA` desde la revisión correspondiente. Conserva juntos los instalables y el manifiesto `SHA256SUMS.txt`. Puedes transferirlos por LAN o medios locales. Si los publicas en GitHub, sube esos mismos archivos al tag correspondiente desde una revisión aprobada de `main`; no recompiles para el espejo ni reemplaces archivos publicados.

El workflow manual [Offline build](.github/workflows/offline.yml) es un adaptador opcional para quienes no tengan cada plataforma nativa. Ejecuta la misma receta, deja artefactos de CI y no publica releases.

### Aceptación del visor antes de mover Latest

Instala el paquete Linux x86_64 candidato en un host KVM sin internet. Desde el equipo operador, expón **solo el puerto del panel**, con WebSocket permitido. Crea dos sesiones, comprueba que sus puertos noVNC directos no se alcanzan y abre ambas con **Open noVNC**. Las claves deben ser distintas y autenticar sus propios escritorios. Comprueba que una conexión sin autorización se rechaza y que detener una sesión cierra su visor sin afectar al otro. Repite la apertura de dos sesiones tras actualizar un host con la versión anterior. La comprobación de integridad por sí sola no sustituye esta prueba.
