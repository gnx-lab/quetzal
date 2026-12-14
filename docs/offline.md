# Artefactos offline de Quetzal

**Offline significa que la instalación no obtiene componentes de internet.** No significa que compilar desde fuentes no necesite cachés, que una web pública funcione sin red o que se prohíba el tráfico en una LAN. La preparación de insumos y la instalación son operaciones separadas, como en [Quetzalcóatl](https://github.com/mayas-alas/quetzalcoatl/blob/f06497fbe99454c90bd7e3ebd83614e5f221ff0a/docs/packaging.md): el mantenedor prepara insumos versionados, se empaqueta su contenido y el destino lo instala sin resolver versiones ni sustituir faltantes por descargas. Los SHA-256 detectan diferencias respecto a un manifiesto confiable; no autentican al publicador ni certifican que una imagen esté libre de secretos.

## Host KVM (Linux x86_64)

Prepara en una máquina de build un binario de Quetzal (`gnxbox`) para Linux x86_64, Firecracker, el kernel `vmlinux` y una imagen limpia `rootfs.ext4` de la plantilla Chrome. La URL de AWS que usa el setup online descarga el **kernel**, no una VM completa. [El builder de la plantilla](../apps/browser-host/templates/chrome/build.sh) construye el filesystem por separado y todavía necesita internet en el builder (Ubuntu, apt, Chrome, Node y Playwright MCP). Usa exclusivamente imágenes base no arrancadas como sesiones reales; no empaquetes perfiles, credenciales, snapshots o `/etc/gnxbox.env`.

El empaquetador consume esos archivos locales y no los cambia ni los descarga. Requiere Python 3.11+ solo en la máquina de empaquetado:

```sh
python3 scripts/package-offline.py host --output quetzal-host-linux-x86_64.tar.gz \
  --binary ./target/release/gnxbox --firecracker ./inputs/firecracker \
  --kernel ./inputs/vmlinux --rootfs ./inputs/rootfs.ext4
```

El resultado contiene `gnxbox`, `host/{firecracker,vmlinux,rootfs.ext4,template.json,SHA256SUMS.txt}` y licencias. Lleva al destino el archivo y su `.sha256` desde una fuente confiable. Extrae en una carpeta nueva y verifica antes de ejecutar el binario:

```sh
sha256sum -c quetzal-host-linux-x86_64.tar.gz.sha256
mkdir quetzal-host
tar -xzf quetzal-host-linux-x86_64.tar.gz -C quetzal-host
cd quetzal-host
./gnxbox verify-host-bundle ./host
sudo install -m 0755 ./gnxbox /usr/local/bin/gnxbox
sudo /usr/local/bin/gnxbox init --bundle ./host
```

Con `--bundle`, el instalador comprueba el manifiesto y los archivos, copia los assets sin reemplazar otros distintos, configura systemd y comprueba el host. Si faltan herramientas del sistema, falla en vez de invocar `apt`. El host requiere KVM, systemd y las herramientas de `gnxbox doctor` ya instaladas. La plantilla viene preparada con su idioma y zona horaria; usa otra imagen si necesitas cambiarlos durante el build. El setup online existente sigue disponible, pero no forma parte de este recorrido.

## Acceso a dispositivos (Windows, macOS y Linux)

A partir de `v0.0.2-beta`, las releases de Quetzal incluyen `quetzal-access-*` con Fungi y sus checksums. Si quieres construir tu propio bundle, prepara el ejecutable del crate `apps/service-access/` para la plataforma elegida y el `.tar.gz` oficial de [Fungi v0.8.1](https://github.com/enbop/fungi/releases/tag/v0.8.1) de esa misma plataforma. El empaquetador verifica el hash fijado en el repo del archivo oficial y extrae solo el ejecutable esperado. Por ejemplo, para Windows x64:

```sh
python scripts/package-offline.py access --platform windows-x86_64 \
  --output quetzal-access-windows-x86_64.tar.gz \
  --binary ./apps/service-access/target/release/quetzal-access.exe \
  --fungi-archive ./inputs/fungi-windows-x86_64.tar.gz
```

Tras verificar el SHA-256 externo, extrae en el equipo cliente. `fungi` y `quetzal-access` quedan juntos; puedes ejecutarlos directamente o copiarlos a una ruta local. Inicializa un perfil nuevo con `fungi init` y sigue [la guía de devices y services](../apps/service-access/README.md). Para operar únicamente en LAN, desactiva `relay_enabled` y `use_community_relays` en `[network]` del perfil nuevo antes de iniciar `fungi daemon`; no reemplaces configuraciones existentes. Mantén claves e identidades fuera del paquete y autoriza cada dispositivo explícitamente.

## Qué falta para cerrar la distribución offline

- Preparar y aprobar un set versionado de Firecracker, kernel y rootfs con origen, arquitectura, avisos de terceros y hashes revisados. Todavía no hay un artefacto de inputs canónico ni una release que lo consuma.
- Decidir si cada distro soportada trae un paquete local de dependencias del host o exige una imagen base ya preparada. Probar instalación y arranque de VM en un host KVM sin salida a internet.
- El guest incluye Playwright MCP si viene preparado en el rootfs, pero la extensión de Chrome usa una URL de actualización. Para exigir esa extensión offline hace falta prepararla como insumo local o excluirla del perfil offline. El `npx` de **Chrome DevTools MCP** es otro camino distinto: necesita Node y el MCP ya preparados localmente para no descargar. El SDK Go/Python no forma parte de los paquetes instalables.
- Añadir al workflow de release un job explícito para el bundle KVM cuando existan insumos verificados. Los paquetes `gnxbox-*` de GitHub son archivos con el binario, no un instalador completo del host.
