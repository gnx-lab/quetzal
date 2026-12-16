# Arquitectura de Quetzal

[Un solo paquete por plataforma](../README.md#usar-el-paquete-sin-conexión) incluye `gnxbox` y sus auxiliares privados en `libexec/`. El cliente puede controlar sesiones por HTTP o abrir servicios por nombre con `gnxbox access`. Solo Linux x86_64 incluye el entorno KVM en `host/`.

[**Arquitectura interactiva →**](architecture.html) · [Ejemplo de uso](quetzal.html) · Descarga el HTML y usa ← → sin conexión.

## Runtime · ejecución y control

[`gnxbox`](../apps/runtime/README.md) ejecuta cada sesión en una microVM Firecracker con disco y red propios. El servidor usa Linux x86_64 con KVM. Una sesión nueva prefiere Chromium en Debian 13, si está instalado, y puede seguir usando una plantilla Chrome existente. El navegador admite noVNC, MCP, CDP y los SDK de [Go](../sdk/go/README.md) y [Python](../sdk/python/README.md).

| Para… | Quetzal ofrece… |
| --- | --- |
| Separar cuentas | Rutas por dominio que abren cada sitio en su sesión con `cdp-mcp --auto-route`. |
| Decidir qué sitios visita un agente | Reglas por sesión, aprobaciones temporales o permanentes y auditoría de dominios públicos. |
| Retomar una tarea | Capturas de memoria y disco, suspensión automática por inactividad de red y reanudación al conectar por CDP. |
| Revisar resultados | Historial de acciones MCP y CDP, métricas de sesión y comparación de descargas desde el host. |

## De la automatización a la intervención humana

En el panel, **Open noVNC** usa el mismo origen que la API: no hay que abrir puertos por sesión para los operadores del Runtime. Para compartir el escritorio con alguien sin acceso a la API, usa Access:

Con `gnxbox fungi daemon` activo en ambos equipos, el anfitrión ejecuta `gnxbox share-novnc envios`. El operador usa `gnxbox access novnc SERVICIO@oficina` con el nombre generado. Fungi conecta ambos dispositivos y puede usar QUIC directo. El navegador abre `/vnc.html` en un puerto local y mantiene la contraseña VNC separada del enlace.

Esta publicación incluye únicamente el visor interactivo. Ctrl+C cierra el acceso compartido sin detener el navegador. [Preparar los equipos y confirmar el transporte](../apps/runtime/README.md#compartir-una-sesión-con-otra-persona).

## Access · conectividad privada

Con el cliente autorizado por el equipo que publica, ejecuta `gnxbox access service open panel@nas --entry web`. Abre la dirección local devuelta con `http://`. Fungi mantiene el puerto al terminar el comando; `gnxbox access service close panel@nas` desconecta el acceso y conserva las preferencias.

Fungi gestiona la conexión por separado de las reglas de salida de la sesión. Access también abre servicios de otros equipos sin depender del Runtime. [Configurar dos dispositivos](../apps/access/README.md).

## SDK y workflows · consumo y orquestación

El SDK traduce llamadas a la API. Un workflow aplica decisiones para una tarea. El [workflow de aprobación por dominio](../workflows/egress-control/domain-approval/README.md) usa Ask para resolver solicitudes temporales; no sustituye las reglas del Runtime ni abre conexiones entre equipos.
