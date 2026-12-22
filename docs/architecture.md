# Quetzal · Decisiones de arquitectura

**Versión de referencia: `0.1.0-beta.7`.** Quetzal separa dónde se ejecuta una tarea, a qué destinos puede salir la sesión y quién puede intervenir. Chromium es la primera carga de trabajo, no la definición del producto.

[Mapa interactivo](local/architecture.html) · [Presentación de producto](local/quetzal.html). Los HTML funcionan sin conexión; usa ← → para cambiar de capítulo o **Pantalla completa**.

## Qué decide cada parte

| Parte | Responsabilidad y límite |
| --- | --- |
| [Runtime](../apps/runtime/README.md) | Ejecuta una sesión por microVM Firecracker con disco y red propios en Linux x86_64 con KVM. El host aplica la política de salida. Asignar una ruta por dominio elige sesión, no autoriza un destino. |
| [Access](../apps/access/README.md) y Fungi | Abren en loopback una entrada de servicio publicada. Fungi gestiona confianza entre dispositivos y transporte; el anfitrión autoriza al cliente. No necesitan Runtime. En los recorridos documentados no se publica su API ni se cambia la salida de una microVM. |
| [SDK Go](../sdk/go/README.md), [SDK Python](../sdk/python/README.md) y MCP de control | Los SDK reutilizan la API HTTP autenticada; MCP ofrece control por stdio o HTTP autenticado. El Runtime aplica los límites. CDP opera Chromium en la sesión elegida y no es requisito para usar el visor. |
| [Workflows](../workflows/README.md) | Orquestan decisiones sobre la API, como el [laboratorio Ask](../workflows/egress-control/domain-approval/README.md). `allow_once` permite ese host exacto durante **300 segundos**, no una sola conexión. Las pruebas sin red no demuestran aplicación en vivo. |

Una sesión se crea, arranca y puede detenerse sin borrar su disco. Auto-idle, si se configura, mide inactividad de red, captura memoria y disco y detiene la microVM. Una conexión CDP puede reabrirla. Restaurar sustituye el disco actual por el guardado; no migra la sesión a otra plantilla.

## Casos hipotéticos y señal de aceptación

Elige la vía según lo que quieras compartir y la comprobación que puedas realizar.

| Necesidad | Conexión |
| --- | --- |
| Operar una sesión desde el panel | **Open noVNC** usa el mismo origen que el panel, WebSocket incluido. Sigue haciendo falta la contraseña VNC. Si reenvías el panel, usa HTTPS o un túnel de confianza; no reenvíes puertos noVNC por sesión. |
| Prestar solo un escritorio | `gnxbox share-novnc envios` publica temporalmente el puente; `gnxbox access novnc SERVICIO@oficina` abre el visor local al cliente autorizado. La contraseña VNC va aparte. No publica API, MCP ni CDP. Ctrl+C retira el servicio en el host sin detener la sesión; `service close` cierra solo el acceso local del cliente. |
| Abrir una aplicación sin Runtime | En la [receta entre redes](../apps/access/README.md#otra-red-con-clientes-fungi), Windows abre `panel@nas` con `fungi service connect panel@nas web` o `gnxbox access service open panel@nas --entry web`. El navegador usa el puerto local devuelto. No se reenvía el puerto HTTP de oficina ni la API del host. |

El salto entre redes requiere UDP alcanzable para QUIC directo u otra ruta que Fungi pueda usar, como TCP directo o un relay configurado. El descubrimiento LAN y una dirección guardada no prueban el transporte activo. El paquete Quetzal para Windows y el CLI oficial de Fungi son opciones distintas. [Fungi v0.8.1](https://github.com/enbop/fungi/releases/tag/v0.8.1) publica además `fungi-android-aarch64.tar.gz` con el CLI nativo `libfungi.so`, no un APK. Quetzal no distribuye un cliente Android ni ha validado el recorrido en un teléfono.

## Evidencia de una entrega

| Escalón | Qué demuestra esa comprobación |
| --- | --- |
| **1. Código y tests** | Los contratos y las decisiones cubiertas. El [CI de PR](../CONTRIBUITE.md#qué-verifica-ci) no construye ni publica la entrega, ni demuestra ejecución real en KVM. |
| **2. Paquete por plataforma** | Inventario e integridad del artefacto exacto tras verificar el SHA-256. [Linux x86_64](../README.md#usar-el-paquete-sin-conexión) incluye el entorno de host; Linux ARM64, macOS ARM64 y Windows x86_64 son solo clientes. Instalar sin descargas no sustituye la red que use el servicio. |
| **3. Host KVM** | Instalación offline con dependencias preparadas, dos sesiones aisladas, un permiso exacto que expira sin añadir reglas persistentes y otro destino denegado. La [aceptación del visor](../CONTRIBUITE.md#aceptación-del-visor-antes-de-mover-latest) exige dos contraseñas distintas vía un solo puerto, rechazo sin autorización y repetición tras actualizar. |
| **4. Dos redes reales** | Rechazo antes de confiar, apertura tras autorizar, ruta activa observada mientras hay tráfico y retirada. Para noVNC, retirar el servicio corta el visor sin detener la sesión. La aceptación entre redes físicas queda pendiente. |

**Observado en un enlace virtual:** Fungi v0.8.1 oficial en Windows abrió `panel@nas web`, publicado desde Quetzal en WSL en el mismo equipo físico. Hubo rechazo sin confianza, HTTP 200 con un stream QUIC directo sin relay y pérdida de acceso al retirar el servicio. No valida redes físicas separadas ni Android.

Registra revisión, paquete, plataforma, entorno y resultado. La inspección y auditoría por sesión ayudan a revisar la operación, no certifican cumplimiento.

## Prioridad y alcance

1. **P0 · Entregado:** sesiones aisladas, salida por sesión, API y SDK, intervención revocable y paquetes locales. La aceptación depende del paquete y del entorno probados.
2. **P1 · Propuesta:** repetir la aceptación en KVM y entre dos redes con los clientes disponibles. Antes de ampliar Ask, demostrar denegación, expiración y un fallo de API visible sin permisos persistentes.
3. **P2 · Propuesta:** piloto Android con Fungi upstream; observar daemon, puerto local, apertura, reconexión y retirada al cambiar de red. No implica un APK ni un Runtime Android.
4. **P3 · Propuesta:** evaluar otra carga solo si conserva arranque, aislamiento de red y estado, e intervención delimitada. No se anuncia una nueva carga, un catálogo de workflows ni una fecha.
