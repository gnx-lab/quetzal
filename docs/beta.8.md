# Alcance candidato de `v0.1.0-beta.8`

Esta lista sirve para decidir qué entra en la próxima beta. No anuncia una release ni asigna una fecha.

| Candidato | Qué entra cuando se cumple |
| --- | --- |
| Documentación y Project 360° | Ya publicados por separado en [GitHub Pages](https://mayas-alas.github.io/quetzal/) y disponibles en `docs/local/`. Se pueden mencionar en las próximas notas; no justifican reconstruir el instalable. |
| Aceptación del instalable | Si beta.8 incluye cambios de software, verificar los cuatro paquetes de esa revisión y repetir la [aceptación del visor](../CONTRIBUITE.md#aceptación-del-visor-antes-de-mover-latest): instalación limpia sin internet y actualización desde beta.7, dos sesiones por el mismo puerto del panel y rechazo sin autorización. La aceptación de beta.7 no sustituye esta prueba. |
| Política de salida | [Ask pasó una prueba HTTP acotada en beta.7](evidence/ask-beta.7.md): denegación, permiso temporal exacto, expiración y error visible sin reglas persistentes. Registrar este resultado como línea base; repetirlo si beta.8 cambia el proxy o el flujo de aprobación. |
| Acceso entre redes | QUIC directo está documentado en Windows–WSL en un solo equipo físico. Solo ampliar la afirmación a dos redes físicas cuando se registre la ruta activa, el rechazo antes de autorizar y el corte al retirar el acceso. Android y VPN de dispositivo quedan fuera del alcance anunciado. |

**Referencia vigente: beta.7.** La instalación limpia offline y la actualización desde beta.6 pasaron en el laboratorio Linux x86_64 con KVM. Ambas arrancaron dos escritorios web por el puerto del panel. No hay un cambio de software acordado para beta.8: la documentación y la evidencia de Ask pueden avanzar sin mover `Latest`.
