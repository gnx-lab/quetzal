# Contribuir a Quetzal

## Flujo de ramas

Usa [GitHub Flow](https://docs.github.com/es/get-started/using-github/github-flow): **`main` es la única rama permanente**, una rama corta por cambio y un PR hacia `main`. No usamos `develop` ni ramas permanentes por versión. Los tags identifican las entregas, no las ramas de trabajo.

| Prefijo | Cuándo usarlo | Ejemplo |
| --- | --- | --- |
| `feat/` | Capacidad nueva | `feat/session-presets` |
| `fix/` | Corrección o reversión de una regresión | `fix/viewer-timeout` |
| `docs/` | Documentación y sitio | `docs/host-guide` |
| `refactor/`, `perf/`, `test/` | Reorganización, rendimiento o pruebas, respectivamente | `test/ask-expiry` |
| `ci/`, `chore/` | Automatización o mantenimiento | `chore/lean-branch-workflow` |
| `release/` | Preparación temporal de una entrega aprobada | `release/0.1.0-beta.8` |

Salvo `release/`, usa un nombre corto en minúsculas con números y guiones. En `release/` usa la versión completa, sin `v`. CI valida los nombres de las ramas **de este repositorio** en los PR a `main`; las ramas de forks están exentas.

### Abrir, integrar y limpiar un cambio

Desde un árbol de trabajo limpio, parte de la última revisión remota de `main`:

```sh
git fetch --prune origin
git switch --no-track -c fix/viewer-timeout origin/main
```

1. Haz un cambio por PR. Ejecuta los checks que cubren lo que cambió y abre un PR a `main` con el objetivo, el alcance y los resultados. Usa un borrador mientras falte trabajo.
2. Resuelve el feedback y actualiza la rama si `main` avanzó. GitHub exige PR y **Release ready** en verde contra la base vigente; no hagas push directo ni reescribas `main`. Integra con **Squash and merge**: el título del PR queda como título del commit.
3. GitHub borra la rama remota al integrar. En local, vuelve a `main`, sincroniza solo por avance rápido y poda las referencias de ramas remotas eliminadas:

   ```sh
   git switch main
   git pull --ff-only --prune origin main
   git branch -d fix/viewer-timeout
   ```

   Después de un squash, `git branch -d` puede rechazar la eliminación aunque el PR esté integrado. Antes de forzarla, comprueba que el PR está fusionado y que el commit local coincide con el último commit incluido en ese PR. Conserva ramas con cambios no integrados o abiertas en otro árbol de trabajo.

### Preparar una entrega

Abre `release/<versión>` solo al cerrar el alcance; para la próxima beta, consulta [el mapa de beta.8](docs/beta.8.md). Sube la versión de ambos crates y sus lockfiles mediante PR. Construye y prueba los paquetes desde la revisión aprobada de `main` y, después de [la aceptación en host](#aceptación-del-visor-antes-de-mover-latest), etiqueta **ese commit** con `v<versión>` y publica esos mismos archivos. Fusionar, etiquetar y publicar son pasos distintos. La documentación en Pages se entrega aparte y no cambia `Latest`.

## Qué verifica CI

`python scripts/package.py version` comprueba que ambos crates tienen la misma versión. En local, ejecuta `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` y `cargo test --locked --manifest-path apps/access/Cargo.toml`. Para el smoke del formato de paquete, compila `gnxbox` y ejecuta `python scripts/package.py smoke RUTA_DEL_BINARIO`.

El [workflow de CI](.github/workflows/ci.yml) ejecuta estas comprobaciones por PR en Ubuntu en el check **Release ready**, además de los checks de SDK y sintaxis. No construye ni publica entregas.

| Área | Comprobación automatizada | Qué no demuestra |
| --- | --- | --- |
| Aplicaciones Rust | Tests de ambas aplicaciones y Clippy con advertencias como errores en `gnxbox` | Que arranque una microVM o se conecten dos dispositivos reales |
| SDK | `go vet`, tests de Go con `-race`, compilación de Python y creación local de un objeto de sesión | Que un servidor acepte la autenticación y cree la sesión |
| Instalación | Sintaxis Bash, verificación de un paquete de host con archivos de prueba y rechazo de insumos corruptos | Que un host sin internet pueda arrancar Chrome |

## Construir los paquetes

La receta corre en una máquina nativa por plataforma. Prepara Rust, Python 3.12+, `protoc` y la caché de Cargo. Consulta el [contrato de distribución del fork](docs/local/architecture.html#gnx-lab-delivery). Descarga antes de desconectar el archivo publicado de GNX Hybrid con `fetch-fungi`; `build` verifica la suma fijada y no recompila ni sustituye el helper.

```sh
cargo fetch --locked
cargo fetch --locked --manifest-path apps/access/Cargo.toml
python scripts/package.py fetch-fungi linux-x86_64 INPUTS
```

Para **Linux x86_64**, prepara la imagen limpia y sus insumos en un equipo conectado con `debootstrap`, `debian-archive-keyring`, `ca-certificates`, `curl`, `xz-utils` y `e2fsprogs`. El script prepara Debian 13 y Chromium por defecto. Conserva el directorio y su manifiesto para reutilizarlos; nunca uses discos de sesiones reales.

```sh
sudo bash scripts/prepare-host.sh DIR
python scripts/package.py build linux-x86_64 INPUTS/fungi-linux-x86_64.tar.gz OUTPUT --host-dir DIR
python scripts/package.py verify OUTPUT --platform linux-x86_64
```

Para reproducir un entorno anterior, `sudo bash scripts/prepare-host.sh DIR chrome` conserva la receta de Google Chrome. No mezcles plantillas ni versiones de una misma plataforma en el directorio de salida.

Para Linux ARM64 y Windows x86_64, usa el archivo fijado de cada plataforma y omite `--host-dir`: producen clientes sin KVM. `build` usa Cargo con `--locked --offline`, no descarga insumos y falla si falta alguno. macOS está fuera de alcance para este fork.

Para distribuir la matriz, reúne los tres paquetes y sus `.sha256` en una carpeta nueva y ejecuta `python scripts/package.py verify CARPETA` desde la revisión correspondiente. Conserva juntos los instalables y el manifiesto `SHA256SUMS.txt`. Puedes transferirlos por LAN o medios locales. Si los publicas en GitHub, sube esos mismos archivos al tag correspondiente desde una revisión aprobada de `main`; no recompiles para el espejo ni reemplaces archivos publicados.

El workflow manual [Offline build](.github/workflows/offline.yml) es un adaptador opcional para quienes no tengan cada plataforma nativa. Ejecuta la misma receta, deja artefactos de CI y no publica releases.

### Aceptación del visor antes de mover Latest

Instala el paquete Linux x86_64 candidato en un host KVM sin internet. Desde el equipo operador, expón **solo el puerto del panel**, con WebSocket permitido. Crea dos sesiones, comprueba que sus puertos noVNC directos no se alcanzan y abre ambas con **Open noVNC**. Las claves deben ser distintas y autenticar sus propios escritorios. Comprueba que una conexión sin autorización se rechaza y que detener una sesión cierra su visor sin afectar al otro. Repite la apertura de dos sesiones tras actualizar un host con la versión anterior. La comprobación de integridad por sí sola no sustituye esta prueba.
