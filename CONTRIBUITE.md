# Contribuir a Quetzal

`main` es la línea de producción. No es la rama de trabajo: los cambios llegan por PR y GitHub hace el merge cuando se cumplen las reglas. Cada entrega tiene **una rama con la próxima versión, sin `v`** (por ejemplo `0.0.3-beta`). Esa rama reúne los commits de todas las features y correcciones de la entrega.

## Entorno de desarrollo

Si la rama de la próxima versión ya existe, clónala directamente:

```sh
git clone --branch 0.0.3-beta --single-branch https://github.com/mayas-alas/quetzal.git
cd quetzal
```

Para abrir una nueva versión, parte de la revisión remota de producción, pero trabaja desde el principio en la rama nueva:

```sh
git fetch origin main
git switch -c 0.0.3-beta FETCH_HEAD
git push -u origin 0.0.3-beta
```

En esa rama, alinea las versiones de `apps/browser-host/Cargo.toml` y `apps/service-access/Cargo.toml` con su nombre y actualiza los dos lockfiles con Cargo. Añade tantos commits por feature como necesites. Un push a la rama de versión ejecuta CI, pero **no publica**. Revisa localmente antes de abrir el PR:

```sh
cargo test --locked
cargo clippy --locked --all-targets
cargo test --locked --manifest-path apps/service-access/Cargo.toml
```

## Promover a producción

1. Abre un PR de la rama de versión hacia `main` y habilita *auto-merge* (`gh pr merge --auto --merge`). Hazlo únicamente cuando quieras publicar esa versión.
2. El check **Release ready** confirma que el nombre de la rama coincide con las versiones, y reúne los checks de Rust, Go, Python y empaquetado. Si está configurado como obligatorio, GitHub fusiona el PR al satisfacerse todas las reglas.
3. El push resultante a `main` inicia [Release](.github/workflows/release.yml). Si la versión ya está publicada, termina sin reemplazar archivos. En otro caso verifica los ocho paquetes, sube los archivos a un borrador y publica `v<versión>` como **Latest** sobre el commit de `main`. Solo la automatización crea el tag. El sufijo `-beta` es parte del nombre, no la marca *Pre-release* de GitHub.
4. Si falla un runner, la release anterior sigue como Latest. Reintenta el job fallido, o ejecuta el workflow manualmente sobre `main`. Si quedó un borrador con archivos parciales, revísalo antes de reintentar; no reemplaces un release ni muevas un tag publicado.

### Ajustes de GitHub para proteger `main`

**Allow auto-merge** debe estar habilitado en Settings → General. Después, en Settings → Rules → Rulesets (o Branches), proteger `main`: exigir PR y el check **Release ready**, bloquear force-push y borrado, y evitar excepciones de bypass para pushes directos. Mantén habilitados los merge commits si se usa `--merge`. El workflow por sí solo no impide un push directo; esa garantía la da la regla remota.

## Receta portable de CI y release

`python scripts/ci.py check` ejecuta los checks sin leer el estado de Git ni usar credenciales. Requiere Python 3.11+, Rust con Clippy, `protoc`, Go con soporte para `-race` y Bash. Cada runner nativo puede ejecutar `python scripts/ci.py release <plataforma> <archivo-fungi-oficial> target/dist`; la receta verifica el insumo de Fungi y las versiones de ambos binarios. Junta las cuatro salidas en una carpeta y ejecuta `python scripts/ci.py verify target/dist` para validar los ocho paquetes y generar `SHA256SUMS.txt`. El build y el empaquetado no suben nada ni crean tags.

En GitHub, `.github/workflows/` asigna runners, mueve los artefactos entre jobs y publica solo desde `main`. En otro proveedor, configura esos mismos pasos con su sistema de artefactos y su API de releases. `target/dist` está ignorado; no se guarda un directorio `releases/` en `main`.

## Entorno productivo

Para instalar, usa los artefactos de [**Latest**](https://github.com/mayas-alas/quetzal/releases/latest) o fija el tag de una release para repetir exactamente un despliegue. Verifica sus checksums y sigue la [guía offline](docs/offline.md). No clones una rama de desarrollo para instalar.

Si necesitas inspeccionar código de producción, clona `main`, pero recuerda que puede contener una versión todavía en build. Para reproducir el binario instalado, consulta su tag:

```sh
git clone --branch main --single-branch https://github.com/mayas-alas/quetzal.git
```
