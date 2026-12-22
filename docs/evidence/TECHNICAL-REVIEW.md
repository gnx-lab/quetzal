# QUETZAL / revisión técnica y de producto

**2026-12-16 · 0.1.0-beta.6 · [commit a647fb5](https://github.com/mayas-alas/quetzal/commit/a647fb58a8fd44091eef5c15c577952e28f2d6c8)**

Quetzal debe posicionarse como un runtime de ejecución gobernada para operaciones digitales y automatización asistida: separa entorno, salida, intervención y acceso. Chromium es la primera carga del diseño, no el producto entero. La ventaja potencial es la combinación de microVM por sesión, política de red, persistencia, intervención humana revocable y acceso privado; no la novedad individual de Firecracker, noVNC o Fungi.

**Dictamen:** Beta técnica distribuible con señales de disciplina de entrega. Recomiendo pilotos controlados, no una afirmación de aislamiento certificado, producción multi-tenant ni disponibilidad de acceso móvil.

## 1. Inventario cuantitativo

70 blobs versionados; 975,889 bytes; 21 archivos Rust (275,943 bytes); 14 archivos de código consultados completos para extracción de firmas y conteo (5,852 líneas físicas). No son LOC del repositorio ni cobertura. Bytes Git sin compresión, incluyen vendor, documentación y lockfiles.

| Dominio | Archivos | KiB | % bytes |
| --- | --- | --- | --- |
| Runtime | 31 | 346.7 | 36.4% |
| Runtime · vendor | 2 | 264.2 | 27.7% |
| Access | 4 | 141.8 | 14.9% |
| Documentación visual | 5 | 98.1 | 10.3% |
| Raíz | 9 | 50.7 | 5.3% |
| SDK | 8 | 21.2 | 2.2% |
| Build / instalación | 3 | 16.4 | 1.7% |
| Workflows | 6 | 9.3 | 1.0% |
| CI | 2 | 4.7 | 0.5% |

## 2. Arquitectura y responsabilidades

Flujo: operador/agente → API/MCP o visor autorizado → Runtime → microVM → proxy de salida → destino. Access/Fungi es una ruta lateral de servicio privado, no el control de egress. La autenticación del visor y contraseña VNC son controles distintos.

| Capa | Stack | Contrato |
| --- | --- | --- |
| Runtime | Rust / Axum / Tokio / Firecracker / nftables | Host Linux x86_64 KVM; disco y red por sesión; API, snapshots, proxy, visor y MCP. |
| Access | Rust / gRPC / Fungi v0.8.1 | Servicio privado con entrada loopback; identidad y transporte delegados a Fungi. Puede funcionar sin Runtime. |
| Workload | Debian 13 / Chromium / Xvfb / noVNC / Playwright MCP | Primera carga; Chrome se conserva por compatibilidad. 2 vCPU y 2560 MiB por defecto. |
| SDK / Workflows | Go / Python / MCP | Clientes de API autenticada y orquestación de decisiones. No son un límite de seguridad independiente. |
| Delivery | Cargo / Python / GitHub Actions | Dos lockfiles, build por plataforma; paquetes offline en destino con insumos preparados. |

## 3. Madurez (juicio analítico, no certificación)

Escala: 0 sin evidencia; 1 diseño; 2 implementación y pruebas parciales; 3 beta distribuida o flujo documentado; 4 validación reproducida en entorno objetivo; 5 operación sostenida y evidencia independiente. Media no ponderada: 2.50/5. El score no es una probabilidad ni un gate de seguridad.

| Dimensión | Nivel / 5 | Justificación | Fuente |
| --- | --- | --- | --- |
| Arquitectura | 3 | Separación real de aplicaciones, red y control; falta validar límites en operación. | [README.md](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/README.md) |
| Seguridad | 2 | Controles implementados; no hay prueba independiente de aislamiento ni RBAC multi-tenant. | [apps/runtime/src/net.rs](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/net.rs) |
| Entrega | 3 | Cuatro assets binarios publicados con checksums; falta revisar procedencia y aceptación del paquete. | [.github/workflows/offline.yml](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/.github/workflows/offline.yml) |
| Testing | 2 | CI PR #10 exitosa; falta cobertura medida y validación KVM reproducida. | [.github/workflows/ci.yml](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/.github/workflows/ci.yml) |
| Operación | 2 | Lifecycle, audit, doctor y snapshots; falta resiliencia y operación de escala. | [apps/runtime/src/session.rs](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/session.rs) |
| Producto | 3 | Casos y límites explícitos; falta evidencia de adopción y resultado de cliente. | [docs/architecture.md](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/docs/architecture.md) |

## 4. Entrega y versiones

Cinco releases recientes consultadas (beta.2–6); cada una tiene 4 binarios. [Tag beta.6](https://github.com/mayas-alas/quetzal/releases/tag/v0.1.0-beta.6) apunta a `231ae5e63d5f258f3a0573006d46564ba92d4bf6`; main avanzó después. GitHub registra prerelease=false. PR #10: CI success en `0fa40a5dab242ce309e30fda41b2d5273678cbd3`; 0 runs encontrados para el SHA de merge exacto. No se verificaron bytes ni firmas de artefactos.

| Plataforma | Rol | MiB beta.6 | Δ beta.5 |
| --- | --- | --- | --- |
| linux-x86_64 | Host + cliente | 566.80 | +0.03% |
| linux-arm64 | Cliente | 19.28 | +0.73% |
| macos-arm64 | Cliente | 17.78 | +0.77% |
| windows-x86_64 | Cliente | 19.58 | +0.57% |

## 5. Evidencia y límites

| Nivel | Resultado |
| --- | --- |
| Observado por esta revisión | Árbol no truncado, código y configuración seleccionados, tag y assets, CI exitosa del PR #10. |
| Reportado por el repositorio | Round trip Windows–WSL de Fungi con QUIC directo; no reproducido aquí. |
| Pendiente | KVM sin internet, dos microVM, egress negativo, visor tras actualización, redes físicas y relay, Android. |
| No evaluado | CVEs de dependencias, benchmark, penetración, licencias transitivas completas, cobertura de tests, retención o adopción. |

## 6. Registro de hallazgos

P0: gate antes de piloto ampliado; P1: madurez siguiente; P2: evolución. Prioridades propuestas, no CVSS.

### F01 · P0 · Separar el control privilegiado del proceso de ejecución

**Aislamiento / Riesgo de diseño.** La unidad systemd no declara User= ni restricciones de sandbox; spawn_firecracker invoca el binario directamente, sin jailer en esta ruta.

**Impacto:** El compromiso del plano de control o VMM tendría un radio de impacto potencialmente mayor. No demuestra una explotación.

**Acción:** Evaluar jailer, usuario y cgroup por sesión, seccomp, permisos mínimos y separación del servicio de administración. Mantener una vía explícita para operaciones TAP/nftables.

**Aceptación:** Host KVM: probar aislamiento de UID, permisos de discos y socket, recuperación y ausencia de regresión de red.

**Fuentes:** [apps/runtime/deploy/gnxbox-api.service#L1-L14](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/deploy/gnxbox-api.service#L1-L14) · [apps/runtime/src/session.rs#L226-L241](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/session.rs#L226-L241)

### F02 · P0 · El token de host no equivale a autorización multiusuario

**Identidad / Brecha de alcance.** check_auth rechaza token vacío y compara Bearer esperado; el visor usa grant vinculado a sesión y PID, cookie HttpOnly/SameSite Strict de 300 segundos. Secure depende de HTTPS.

**Impacto:** Un operador con token administrativo tiene una superficie más amplia que un invitado; no hay evidencia suficiente de roles por identidad o sesión en el alcance revisado.

**Acción:** Separar credenciales de operador, automatización y observador; definir scopes, caducidad, rotación y revocación. Exigir TLS en despliegues no locales.

**Aceptación:** Matriz negativa por identidad, sesión, API, MCP y visor; comprobar revocación de conexiones activas y reconexiones.

**Fuentes:** [apps/runtime/src/server.rs#L78-L104](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/server.rs#L78-L104) · [apps/runtime/src/viewer.rs#L101-L190](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/viewer.rs#L101-L190) · [apps/runtime/README.md](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/README.md)

### F03 · P0 · Demostrar el contrato de salida, no solo la regla generada

**Red / Validación pendiente.** nftables establece drops por interfaces fc-br* y excepciones de proxy/servicios; dial_public resuelve DNS y rechaza direcciones privadas/locales antes de conectar. Las pruebas declaradas no verifican el host KVM real.

**Impacto:** La garantía depende de aplicación efectiva de reglas, familias de IP, configuración y comportamiento tras fallas o cambios de sesión.

**Acción:** Ejecutar suite KVM de egress negativo, dos sesiones, DNS mixto, IPv6, expiración y recuperación de firewall. Documentar que modos permisivos cambian el contrato.

**Aceptación:** Cero conexiones nuevas a destinos prohibidos en casos definidos; evidencia de política por sesión, fallos y restauración.

**Fuentes:** [apps/runtime/src/net.rs#L65-L187](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/net.rs#L65-L187) · [apps/runtime/src/proxy.rs#L547-L593](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/proxy.rs#L547-L593) · [docs/architecture.md](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/docs/architecture.md)

### F04 · P0 · Lifecycle transaccional y recuperación de fallos parciales

**Disponibilidad / Riesgo de consistencia.** start crea TAP, lanza Firecracker, guarda PID y sincroniza firewall antes de esperar socket/configurar VMM; existen múltiples puntos de retorno por error en esa secuencia.

**Impacto:** Debe verificarse que un fallo intermedio no deja procesos, interfaces o metadatos incoherentes. No se verificó un leak en ejecución.

**Acción:** Introducir estados explícitos y rollback idempotente o reconciliador de recursos; pruebas de fallos inyectados tras cada paso.

**Aceptación:** Después de cada error inducido, doctor e inspect son consistentes; reintentar start/stop no deja recursos huérfanos.

**Fuentes:** [apps/runtime/src/session.rs#L312-L352](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/session.rs#L312-L352)

### F05 · P1 · allow_once es una ventana temporal, no una sola conexión

**Gobernanza / Semántica confirmada.** resolve_request guarda el hostname durante 300 segundos; el workflow documenta agrupación por host, no por puerto ni conexión.

**Impacto:** Una interfaz que prometa un único acceso puede inducir una interpretación incorrecta del permiso.

**Acción:** Usar etiqueta Allow for 5 min, mostrar host, expiry y scope; decidir si se requiere política por conexión/puerto. No anunciar revocación de streams existentes sin prueba.

**Aceptación:** Prueba de nuevas conexiones antes/después de TTL y de conexiones ya abiertas; UI, SDK y MCP usan la misma semántica.

**Fuentes:** [apps/runtime/src/proxy.rs#L207-L259](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/proxy.rs#L207-L259) · [workflows/egress-control/domain-approval/README.md](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/workflows/egress-control/domain-approval/README.md)

### F06 · P1 · Trazabilidad operativa, no registro de cumplimiento

**Auditoría / Límite confirmado.** append escribe JSONL con errores de escritura ignorados; clear trunca el archivo; list_recent lee el archivo completo. Hay redacción de URL y clasificación CDP.

**Impacto:** Pérdidas silenciosas, crecimiento de I/O y modificación de registros limitan su valor forense.

**Acción:** Métricas de errores, rotación, límites, retención, identificador de actor, correlation ID y exportación independiente si se exige integridad.

**Aceptación:** Pruebas de disco lleno, rotación, redacción y retención; diferenciar registro best-effort de auditoría verificable.

**Fuentes:** [apps/runtime/src/audit.rs#L41-L92](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/audit.rs#L41-L92) · [apps/runtime/src/audit.rs#L93-L140](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/audit.rs#L93-L140)

### F07 · P0 · Convertir QUIC virtual en evidencia de acceso remoto real

**Acceso privado / Evidencia parcial.** La documentación reporta Windows Fungi nativo ↔ WSL en un solo host físico: rechazo inicial, HTTP 200, QUIC directo y retirada. Access valida loopback; Fungi controla confianza y transporte.

**Impacto:** No acredita NAT traversal, relay, redes físicas separadas, movilidad ni Android.

**Acción:** Probar dos redes físicas, TCP/QUIC/relay según disponibilidad, retirada con stream activo, separación entre noVNC y API. Registrar ruta activa y tiempos.

**Aceptación:** Paquete exacto, dos equipos, evidencia de rechazo y acceso, pérdida de acceso al retirar y sesión aún viva; sin exponer plano de control.

**Fuentes:** [docs/architecture.md](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/docs/architecture.md) · [apps/access/README.md](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/access/README.md) · [apps/access/src/main.rs#L288-L335](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/access/src/main.rs#L288-L335) · [apps/runtime/src/share.rs#L194-L230](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/share.rs#L194-L230)

### F08 · P1 · Integridad de insumos; verificar procedencia del release

**Supply chain / Riesgo de distribución.** package.py verifica SHA-256 de Fungi, manifiestos y builds Cargo offline/locked. CI usa acciones por etiquetas y toolchain estable; beta.6 está publicada con prerelease=false. El tag apunta al commit anterior a main.

**Impacto:** Checksum del mismo canal no establece autenticidad independiente. El indicador Latest puede sugerir estabilidad mayor que beta.

**Acción:** Firmar artefactos/manifest, SBOM, attestations, fijar acciones por SHA y toolchain; evaluar snapshot de paquetes Debian; marcar beta como prerelease y publicar commit exacto.

**Aceptación:** Verificación de firma independiente, manifiesto de insumos, política de vulnerabilidades y enlace tag→artefacto→CI→aceptación KVM.

**Fuentes:** [scripts/package.py#L33-L102](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/scripts/package.py#L33-L102) · [scripts/package.py#L155-L225](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/scripts/package.py#L155-L225) · [.github/workflows/offline.yml](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/.github/workflows/offline.yml) · [.github/workflows/ci.yml](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/.github/workflows/ci.yml)

### F09 · P1 · Proteger contratos antes de expandir módulos centrales

**Mantenibilidad / Indicador estructural.** server.rs 1101 líneas físicas, proxy.rs 843, mux.rs 840, session.rs 734; el workspace separa Access con lockfile independiente y existe SDK Go/Python.

**Impacto:** Tamaño no equivale a complejidad ciclomática, pero concentra revisión y responsabilidad; aumenta costo de cambios transversales.

**Acción:** Dividir por capacidades cuando exista un motivo de cambio, contratos API versionados, pruebas de integración de SDK y paridad de errores; no fragmentar por estética.

**Aceptación:** Contract tests para API/SDK/MCP, fixtures de errores y compatibilidad backward; medir cobertura real por rama crítica.

**Fuentes:** [apps/runtime/src/server.rs](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/server.rs) · [apps/runtime/src/proxy.rs](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/proxy.rs) · [apps/runtime/src/mux.rs](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/mux.rs) · [apps/runtime/src/session.rs](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/src/session.rs) · [Cargo.toml](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/Cargo.toml)

### F10 · P2 · Preservar la taxonomía de capacidades, no una colección de demos

**Producto / Oportunidad.** apps/runtime, apps/access, sdk y workflows/egress-control/domain-approval separan ejecución, conectividad, integración y operación. Persiste chrome como plantilla de compatibilidad y Chromium como preferencia nueva.

**Impacto:** Una marca centrada exclusivamente en navegador oculta el modelo de ejecución y gobernanza; prometer workloads aún no probados diluye credibilidad.

**Acción:** Mantener Runtime/Access/SDK/Workflows, definir contrato de workload y usar browser workspace como primera capacidad. Corregir CONTRIBUITE.md a CONTRIBUTING.md y actualizar enlaces.

**Aceptación:** Navegación de onboarding por caso, enlaces íntegros, compatibilidad documentada y segunda carga solo con prueba de aislamiento equivalente.

**Fuentes:** [README.md](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/README.md) · [docs/architecture.md](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/docs/architecture.md) · [CONTRIBUITE.md](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/CONTRIBUITE.md) · [apps/runtime/README.md](https://github.com/mayas-alas/quetzal/blob/a647fb58a8fd44091eef5c15c577952e28f2d6c8/apps/runtime/README.md)

## 7. Estrategia de producto

Alternativas por categoría: automatización de browser (Playwright), aislamiento de workloads (Firecracker), acceso privado (Fungi/Tailscale), escritorio remoto (noVNC). No hay benchmark comparativo de mercado en esta revisión. Propuesta: competir por el flujo integrado y la evidencia de control, no por reemplazar cada dependencia. Early access: invitaciones limitadas por capacidad real de soporte, con checklist y resultados medibles; no inventar escasez.

| Segmento | Hipótesis de valor | Medición | Límite |
| --- | --- | --- | --- |
| AI / operaciones asistidas | Sesiones para agentes con intervención humana, límites de egress y estado persistente. | Tiempo hasta primera sesión, tareas completadas, intervención exitosa. | No es un framework agentic ni garantiza seguridad del agente. |
| Security / acceso de terceros | Compartir un escritorio o servicio sin publicar toda la API. | Tiempo de onboarding, rechazo no autorizado, revocación observada. | No equivale a ZTNA enterprise ni sustituto general de VPN. |
| Edge / infraestructura privada | Procesamiento y control en host del operador, instalación sin descargas en destino. | Éxito offline, recuperación, consumo por sesión. | No implica operación desconectada de un sitio web externo. |
| Post-quantum / blockchain | Hipótesis futura: agilidad criptográfica de transporte o attestations firmadas si hay demanda. | Threat model y prueba de interoperabilidad antes de implementar. | No existe evidencia de PQC ni blockchain implementados; evitar claims. |

## 8. Roadmap propuesto

Estimaciones de horizonte orientativas, no compromisos. Gate P0 bloquea escalado, independientemente del score promedio.

| Horizonte | Gate | Hallazgos | Criterio de salida |
| --- | --- | --- | --- |
| 0–2 semanas | Gate de confianza | F01,F02,F03,F04,F07 | Dos sesiones KVM, egress, dos redes, acceso revocable y rollback. Adjuntar logs reproducibles. |
| 2–6 semanas | Piloto privado | F05,F06,F08,F09 | Onboarding guiado, versión firmada, contract tests y métricas de tareas reales. 3–5 operadores voluntarios como objetivo, no dato actual. |
| 6–12 semanas | Expandir con evidencia | F10 | Evaluar Android upstream y segunda carga con contrato de aislamiento; priorizar por resultados del piloto. |

## 9. Métricas de piloto

| KPI | Fórmula | Interpretación |
| --- | --- | --- |
| Activación | operadores que completan primera sesión / operadores que iniciaron onboarding | Medir cohorte, no visitas |
| Intervención | handoffs exitosos / handoffs intentados | Registrar recuperación, latencia y sesión preservada |
| Seguridad | casos negativos pasados / casos negativos definidos | 100% de matriz acordada antes de ampliar piloto |
| Costo operacional | MiB pico, CPU, almacenamiento y tiempo de arranque por sesión | p50/p95 bajo carga definida; 2560 MiB es configuración, no benchmark |
| Retención | operadores con segunda tarea en 7 días / operadores activados | Validar interés antes de escalar |

## 10. Reproducibilidad y fuentes

Consulta GitHub por conector a 2026-12-16, árbol `c30a0543075ce31d8a50d047e51332b36599007a` no truncado. [Repositorio](https://github.com/mayas-alas/quetzal), [PR #10](https://github.com/mayas-alas/quetzal/pull/10), [árbol](https://github.com/mayas-alas/quetzal/tree/a647fb58a8fd44091eef5c15c577952e28f2d6c8), [releases](https://github.com/mayas-alas/quetzal/releases). Los datos incluidos son transcripciones estructuradas de la respuesta, no un clon ni un dump íntegro. Python agrega y valida inventario, tamaños y prioridades; la evaluación cualitativa está en JSON. No se ejecutó Rust, KVM ni se descargaron binarios; el intento de git remoto desde el contenedor falló por DNS. No hay cambios al repositorio. Ejecutar `python analysis/build.py` desde el ZIP extraído.
