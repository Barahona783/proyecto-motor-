# Proyecto Motor

Motor de videojuegos nativo en migración gradual desde la demo web existente.

## Arquitectura acordada

- **Rust:** núcleo del motor y editor nativo basado en `egui`.
- **C++:** SDK para módulos de juego y plugins mediante una ABI C versionada.
- **Gráficos:** `wgpu`, con Windows y Linux como primeras plataformas.
- **Datos:** proyectos y escenas en JSON versionado y validado; los assets grandes se mantienen como archivos binarios.

## Estado actual de la migración

La implementación web anterior se conserva como referencia durante la migración. La nueva base está en `crates/engine-core`, el contrato inicial de plugins C++ en `cpp-sdk/include` y los esquemas de datos en `schemas/`.

El núcleo inicial implementa un presupuesto de memoria que rechaza asignaciones fuera del límite y protege el contador contra desbordamientos o liberaciones incorrectas. Todavía no están implementados el editor `egui`, el renderer `wgpu`, el cargador de plugins dinámicos ni el sistema de recursos/escenas.

## Validación local

```sh
cargo fmt --check
cargo test --workspace
g++ -std=c++17 -Wall -Wextra -Werror -Icpp-sdk/include -fsyntax-only cpp-sdk/examples/hello_plugin.cpp
```

Los esquemas JSON están en `schemas/scene-v1.schema.json` y `schemas/project-v1.schema.json`. Un cambio incompatible debe crear una nueva versión de esquema; no se deben reinterpretar silenciosamente archivos de versiones anteriores.
