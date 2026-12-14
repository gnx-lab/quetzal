# Arquitectura de Quetzal

```text
apps/
├── browser-host/           gnxbox; sesiones Chrome y API HTTP
│   ├── deploy/             systemd y configuración de ejemplo
│   ├── src/                control de sesiones, red y clientes del host
│   └── templates/chrome/   receta de construcción y manifiesto de la imagen
└── service-access/         quetzal-access; devices y services vía Fungi
sdk/
├── go/                     módulo Go de la API HTTP del host
└── python/                 paquete Python gnxbox y ejemplos
scripts/                    instalación y preparación de bundles
```

## Límites de ejecución

| Componente | Consume | No administra |
| --- | --- | --- |
| Browser Host | KVM, Firecracker, kernel y una imagen Chrome preconstruida para instalación offline. | Identidades de dispositivos ni túneles Fungi. |
| Service Access | Cliente gRPC de Fungi y un daemon Fungi local. El daemon decide identidad, confianza, transporte y apertura de puertos locales. | Ciclo de vida de microVM, firewall ni política de egreso. |
| SDKs | API HTTP y autenticación del Browser Host. | gRPC de Fungi ni instalación de runtimes. |

El workspace Cargo de la raíz contiene únicamente `browser-host`: `cargo build`, `cargo test` y `cargo clippy` desde la raíz no resuelven Fungi. `service-access` tiene su propio lockfile y se construye indicando su manifest. No hay un workspace común que obligue a preparar las dos cadenas de dependencias.

Los scripts en la raíz ensamblan los instalables **desde archivos locales**; no son propietarios del código ni de las plantillas de una app. El bundle `host` contiene `gnxbox` y el payload de Firecracker. El bundle `access` contiene `quetzal-access` y el ejecutable oficial de Fungi. No se copian claves, perfiles ni credenciales a estos bundles. La [guía offline](offline.md) distingue lo empaquetable de lo que todavía requiere validación en un host desconectado.
