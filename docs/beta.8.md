# Alcance candidato de `v0.1.0-beta.8`

Esta lista sirve para decidir qué entra en la próxima beta. No anuncia una release ni asigna una fecha.

| Candidato | Qué entra cuando se cumple |
| --- | --- |
| Documentación y Project 360° | Separación de guías Markdown, sitio estático accesible en local y despliegue de Pages independiente. Incluirlo en las notas solo después de fusionar el cambio y verificar la URL pública y la vista local. |
| Aceptación del instalable | Si beta.8 incluye cambios de software, verificar los cuatro paquetes de esa revisión y repetir la [aceptación del visor](../CONTRIBUITE.md#aceptación-del-visor-antes-de-mover-latest): instalación limpia sin internet y actualización desde beta.7, dos sesiones por el mismo puerto del panel y rechazo sin autorización. La aceptación de beta.7 no sustituye esta prueba. |
| Política de salida | No afirmar validación en vivo de Ask hasta registrar en KVM una denegación, permiso temporal para el destino exacto, expiración y fallo visible sin reglas persistentes. No hace falta añadir funcionalidades de egress para publicar estas docs. |
| Acceso entre redes | QUIC directo está documentado en Windows–WSL en un solo equipo físico. Solo ampliar la afirmación a dos redes físicas cuando se registre la ruta activa, el rechazo antes de autorizar y el corte al retirar el acceso. Android y VPN de dispositivo quedan fuera del alcance anunciado. |

**Referencia vigente: beta.7.** La instalación limpia offline y la actualización desde beta.6 pasaron en el laboratorio Linux x86_64 con KVM. Ambas arrancaron dos escritorios noVNC por el puerto del panel. El PR de documentación no cambia Runtime, Access, SDK, empaquetado, tags ni `Latest`.
