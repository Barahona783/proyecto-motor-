# Proyecto Motor

Motor de videojuegos nativo en migración gradual desde la demo web existente.

## Arquitectura acordada

- **Rust:** núcleo del motor y editor nativo basado en `egui`.
- **C++:** SDK para módulos de juego y plugins mediante una ABI C versionada.
- **Gráficos:** `wgpu`, con Windows y Linux como primeras plataformas.
- **Datos:** proyectos y escenas en JSON versionado y validado; los assets grandes se mantienen como archivos binarios.

## Estado actual de la migración

La implementación web anterior se conserva como referencia durante la migración. La base nativa está en `crates/engine-core` y `crates/editor`, el contrato de plugins C++ en `cpp-sdk/include` y los esquemas de datos en `schemas/`.

El núcleo implementa un presupuesto de memoria comprobado, un gestor de recursos con leases y descarga por scope, mundos con entidades y zonas identificadas, carga/guardado JSON validado, ciclo de vida de sistemas, reloj y game loop de pasos fijos, eventos, mapeo de entrada, mezcla lógica de audio, pipeline de comandos de render y carga dinámica de plugins C++. El editor inicial ofrece listado e inspección básica de entidades, vista de escena con egui sobre wgpu y carga/guardado de JSON.

Esta etapa es una base extensible, no una migración completa: el mixer todavía no envía audio a un dispositivo, el viewport muestra primitivas 2D y la implementación web sigue siendo la referencia para las funciones aún no migradas.

## Validación local

```sh
cargo fmt --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
g++ -std=c++17 -Wall -Wextra -Werror -Icpp-sdk/include -fsyntax-only cpp-sdk/examples/hello_plugin.cpp
```

Inicia el editor con `cargo run -p motor-editor`.

Los esquemas JSON están en `schemas/scene-v1.schema.json` y `schemas/project-v1.schema.json`. Un cambio incompatible debe crear una nueva versión de esquema; no se deben reinterpretar silenciosamente archivos de versiones anteriores.
