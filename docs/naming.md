# Nombres y estructura

Quetzal tiene tres responsabilidades: **administrar un host de navegador**, **abrir servicios en otros dispositivos** y **ofrecer SDKs para la API del host**. Adoptamos nombres por responsabilidad: `apps/browser-host`, `apps/service-access` y `sdk/`. Los nombres públicos de las apps son `gnxbox` y `quetzal-access`.

| Propuesta | Directorios y superficie | Cuándo elegirla |
| --- | --- | --- |
| **Por responsabilidad (adoptada)** | `apps/browser-host/`, `apps/service-access/`, `sdk/go/`, `sdk/python/`. `gnxbox` y `quetzal-access`; distribución `quetzal-host-*` y `quetzal-access-*`. | Si las dos apps comparten marca, pero no siempre se instalan juntas ni comparten daemon. |
| **Un CLI con subcomandos** | `quetzal browser …` y `quetzal access device …` / `quetzal access service …`; componentes internos `browser` y `access`. | Si se quiere un solo punto de entrada; primero hay que definir cómo mantener ligeros los paquetes por plataforma. |
| **Host arriba, acceso como producto hermano** | Binario anfitrión `gnxbox` en la raíz y `apps/service-access/` con un binario `quetzal-access`; `sdk/go` y `sdk/python` siguen describiendo la API del host. | Migración pequeña sin mezclar el instalador del host con Fungi. |

`service-access` nombra la app en el árbol y `access` la distribución. `client.go` y `client.py` siguen siendo nombres internos, no nombres de aplicaciones. `personal/` y `quetzal-personal` eran nombres de trabajo previos a la publicación.

La ruta importable del SDK Go pasa de `github.com/mayas-alas/quetzal/go/gnxbox` a `github.com/mayas-alas/quetzal/sdk/go`; el identificador `gnxbox` del paquete se conserva. Python mantiene `import gnxbox`. No cambian el binario publicado `gnxbox`, las unidades systemd ni los contratos de HTTP y `SessionMeta`. Consulta [Arquitectura](architecture.md) para el árbol y los límites.
