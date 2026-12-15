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

## Construir los paquetes

En GitHub Actions, selecciona **Offline build**, pulsa **Run workflow** y elige `main`. El flujo genera artefactos, sin crear un tag ni publicar una versión. Las entregas anteriores no contienen este paquete. Conserva el identificador de la ejecución y el commit para reproducirla.

Para trabajar en local, `python scripts/ci.py check` requiere Python 3.11+, Rust con Clippy, `protoc`, Go con soporte para `-race` y Bash. La máquina de construcción puede obtener dependencias e imágenes por red. El equipo de destino no necesita hacerlo.

Ejecuta la receta en cada plataforma nativa. Sustituye `PLATFORM` por `linux-x86_64`, `linux-arm64`, `macos-arm64` o `windows-x86_64`, `FUNGI_ARCHIVE` por la ruta del archivo oficial de Fungi para ese destino y `OUTPUT` por el directorio de salida:

```sh
python scripts/ci.py release PLATFORM FUNGI_ARCHIVE OUTPUT [--host-dir DIR]
```

Solo en Linux x86_64 es obligatorio preparar `DIR` y pasarlo a la receta. Usa un directorio dedicado y una imagen limpia, sin datos de sesiones reales:

```sh
sudo bash scripts/prepare-host.sh DIR
python scripts/ci.py release linux-x86_64 FUNGI_ARCHIVE OUTPUT --host-dir DIR
```

En las otras tres plataformas omite `--host-dir`. Reúne los cuatro archivos `gnxbox-vVERSION-PLATFORM.tar.gz` (`.zip` en Windows) en `target/dist` y ejecuta `python scripts/ci.py verify target/dist` para verificar los paquetes y generar el `SHA256SUMS.txt` externo. Entrega al usuario el archivo de su plataforma y las [instrucciones de verificación](README.md#usar-el-paquete-sin-conexión).
