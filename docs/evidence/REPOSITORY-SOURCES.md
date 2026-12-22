# Registro de evidencia

Fecha de consulta: 2026-12-16. GitHub connector. La revisión se fija a `a647fb58a8fd44091eef5c15c577952e28f2d6c8` en main. Árbol `c30a0543075ce31d8a50d047e51332b36599007a`, no truncado. Las entradas tabulares son transcripciones de campos obtenidos, no respuestas API completas.

- [Branch main](https://api.github.com/repos/mayas-alas/quetzal/branches/main): protección activa y check Release ready.
- [Árbol exacto](https://api.github.com/repos/mayas-alas/quetzal/git/trees/c30a0543075ce31d8a50d047e51332b36599007a?recursive=1): 70 blobs.
- [Tag beta.6](https://api.github.com/repos/mayas-alas/quetzal/git/ref/tags/v0.1.0-beta.6): commit `231ae5e63d5f258f3a0573006d46564ba92d4bf6`.
- [Releases](https://api.github.com/repos/mayas-alas/quetzal/releases?per_page=5): beta.2–6, cada una 4 binarios, 4 sidecars SHA-256 y un manifiesto.
- [PR #10](https://github.com/mayas-alas/quetzal/pull/10): merged, head `0fa40a5dab242ce309e30fda41b2d5273678cbd3`, merge igual al commit revisado. Consulta de workflow runs por head PR: CI completed/success. Consulta por merge exacto: total_count 0.
- Lectura completa de README principal (main observado), architecture.md, README Runtime, README Access, Cargo.toml de raíz y ambos crates, ci.yml, offline.yml, CONTRIBUITE.md y README de domain approval. Extracción de firmas/indicadores y conteo de líneas físicas en los 14 archivos de sampled_code.csv. Lecturas focalizadas de rangos citados en findings.json. Los enlaces de código en el informe usan el commit fijo.

La evidencia Windows–WSL proviene de documentación del proyecto, no de observación de esta revisión. El conector permitió lectura, pero el clon por red en el contenedor falló por DNS; no se compiló, ejecutó ni verificó un artefacto. No se han medido cobertura, complejidad ciclomática, desempeño, vulnerabilidades transitivas o adopción. Las prioridades, horizontes y puntuaciones son criterio analítico propuesto. El inventario sí cubre todos los blobs del árbol devuelto, no todos los contenidos a nivel línea.
