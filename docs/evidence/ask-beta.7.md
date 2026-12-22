# Modo Ask en `v0.1.0-beta.7`

## Entorno y alcance

- Artefacto: `gnxbox-v0.1.0-beta.7-linux-x86_64.tar.gz`, SHA-256 `d87740273235f0f143b3e6ab0b27a8cf84c5baea4096c8600d55123705464814`, verificado antes de instalar. [Release beta.7](https://github.com/mayas-alas/quetzal/releases/tag/v0.1.0-beta.7).
- Instalación nueva en laboratorio Linux x86_64 con KVM, aislada del host de demostración y sin ruta a internet. Una sesión de navegador, proxy integrado, modo Ask y lista persistente vacía.
- Un servidor HTTP de prueba en una dirección reservada para documentación, dentro del mismo entorno aislado, atendió nombres `.test`. Las solicitudes de control usaron el proxy de la sesión y la API de aprobación. Una navegación adicional salió del navegador invitado.
- La prueba se limita a solicitudes HTTP nuevas, el destino exacto y el flujo de decisión. No mide qué ocurre con conexiones ya abiertas, DNS externo, múltiples sesiones, redes físicas, dispositivos móviles ni el aislamiento de toda la plataforma. No sustituye la aceptación de un paquete beta.8.

## Resultados observados

| Caso | Resultado |
| --- | --- |
| Destino sin permiso | La solicitud quedó pendiente; al denegar devolvió HTTP 403 y el servidor de prueba no recibió tráfico. |
| Acción inválida de API | Devolvió HTTP 400; la solicitud siguió pendiente y la lista persistente no cambió. |
| `allow_once` | Liberó la solicitud y permitió repetirla para el mismo nombre, con HTTP 200. Un subdominio siguió requiriendo su propia aprobación y devolvió HTTP 403 al denegarlo. |
| Navegador invitado | Una navegación al destino aprobado llegó al servidor de prueba a través del proxy de la sesión. |
| Expiración | Tras esperar el plazo real de 300 segundos, una solicitud nueva volvió a quedar pendiente y devolvió HTTP 403 al denegarla. La lista persistente permaneció vacía. |
