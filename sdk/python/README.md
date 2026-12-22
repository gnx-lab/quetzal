# SDK de Python para Quetzal

Cliente de la API HTTP de Runtime sin dependencias de Python adicionales. Úsalo para consultar sesiones, operar su ciclo de vida y construir flujos de aprobación. El cliente no aloja microVM ni aplica reglas de red: esas responsabilidades son del [anfitrión](../../apps/runtime/README.md).

## Instalar y conectarse

Necesitas Python 3.10 o posterior, un anfitrión accesible y su token de administración. Desde la raíz del repositorio:

```sh
python -m pip install -e sdk/python
```

Configura `GNXBOX_URL` con la dirección del panel, por ejemplo `http://127.0.0.1:18085`, y `GNXBOX_API_TOKEN` mediante tu gestor de secretos o entorno local. No guardes el token en el código ni lo envíes por HTTP sin protección fuera del equipo local.

## Consultar sesiones

Este ejemplo no crea ni cambia ninguna sesión:

```python
import os

from gnxbox import GnxboxClient

client = GnxboxClient(os.environ["GNXBOX_URL"], token=os.environ["GNXBOX_API_TOKEN"])
for session in client.list_sessions():
    print(session["name"])
```

Si la conexión no funciona, comprueba primero que la URL sea la del panel y que el token pertenezca a ese anfitrión. Para añadir decisiones sobre destinos pendientes, sigue el [laboratorio de aprobación por dominio](../../workflows/egress-control/domain-approval/README.md). Para automatizar el navegador, usa el [túnel CDP o MCP](../../apps/runtime/README.md#automatizar-y-revisar) según la tarea.
