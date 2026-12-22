# Aprobación temporal por dominio

Este workflow de laboratorio muestra cómo decidir solicitudes del modo Ask de Quetzal. El proxy del anfitrión aplica el resultado; el runner no constituye una frontera de seguridad independiente ni una política de producción.

## Ejecutar en una sesión de laboratorio

Necesitas Python 3.10+, un [anfitrión autorizado con KVM](../../../apps/runtime/README.md), el proxy integrado y una plantilla de navegador instalada. Desde la raíz:

```sh
python -m pip install -e sdk/python
# Configura GNXBOX_API_TOKEN de forma segura antes de ejecutar.
python workflows/egress-control/domain-approval/run.py \
  --allow-host www.wikipedia.org --allow-host upload.wikimedia.org
```

El runner usa `http://127.0.0.1:18085` por defecto. Define `GNXBOX_URL` o usa `--url` para otro anfitrión. Usa una conexión local, reenviada por un túnel de confianza o con HTTPS.

1. El runner crea una sesión nueva, con nombre aleatorio, modo Ask y lista persistente vacía. Si el nombre ya existe, falla en lugar de reusar una sesión.
2. Abre el escritorio desde el panel o usa la URL del visor que imprime. Desde la página en blanco, navega a un destino de prueba y observa la decisión en la terminal.
3. Pulsa **Ctrl+C** al acabar. Si la API devuelve un error, el runner lo muestra e intenta detener su sesión. Conserva el disco para limpieza explícita en el anfitrión.

## Qué aprueba el runner

Cada `--allow-host` nombra un host exacto; no distingue mayúsculas y admite un punto final. Usa punycode para nombres internacionalizados. No acepta comodines, URL, puertos ni direcciones IP. Envía `allow_once` para los nombres indicados y `deny` para los demás, sin añadir reglas permanentes. Un sitio que use otros hosts puede mostrarse incompleto.

`allow_once` libera las solicitudes pendientes de ese nombre y lo permite por **300 segundos**, no una sola conexión ni solo el puerto que aparece en la solicitud. Siguen vigentes las demás restricciones del anfitrión.

## Cómo verificarlo

```sh
python -m unittest discover -s workflows/egress-control/domain-approval -p 'test_*.py'
```

Estos tests sin red comprueban el nombre exacto, un error de API y el rechazo de reutilización de sesión. Para la prueba real y sus límites, consulta [Ask en beta.7](../../../docs/evidence/ask-beta.7.md).
