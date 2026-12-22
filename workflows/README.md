# Flujos operativos

Los workflows automatizan decisiones sobre la API de Quetzal. Un flujo decide **qué solicitar**; Runtime aplica los permisos y aísla la sesión. Si solo necesitas un cliente reutilizable, usa [Python](../sdk/python/README.md) o [Go](../sdk/go/README.md).

| Dominio | Capacidad | Alcance |
| --- | --- | --- |
| Control de salida | [Aprobación temporal por dominio](egress-control/domain-approval/README.md) | Crea una sesión desechable en modo Ask y decide por nombre de host exacto, sin añadir reglas persistentes. |

Empieza por las pruebas sin red; para una comprobación en vivo usa una sesión de laboratorio y registra versión, destino y resultado. Consulta [qué se observó en beta.7](../docs/evidence/ask-beta.7.md) y qué quedó fuera.
