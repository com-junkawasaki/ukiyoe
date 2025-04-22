# Hokusai

Hokusai is a type-safe rendering engine that integrates wgpu, Rustate, TSX (HTML/CSS), and A-Frame for modern GPU-accelerated applications.

## Architecture

The engine is built around five key components:

1. **State Machine** - Engine and resource state management using Rustate
2. **Renderer Core** - wgpu-based GPU initialization, pipeline registration, and frame rendering
3. **DSL Code Generator** - Converts TSX (HTML/CSS/Tailwind/A-Frame) to Rust code at build time
4. **Scene Graph** - Manages entities and components generated from A-Frame tags
5. **UI Layer** - Renders overlay UI using HTML-like elements with Tailwind CSS

## Project Structure

```
hokusai/
├── crates/
│   ├── core/       # Core types and state machine definitions
│   ├── dsl/        # TSX parser and code generator
│   ├── renderer/   # wgpu-based rendering implementation
│   ├── scene/      # Scene graph and A-Frame component management
│   └── ui/         # UI overlay rendering with Tailwind
└── examples/       # Example applications
```

## Features

- **Type Safety**: Strong typing throughout the entire rendering pipeline
- **Declarative Rendering**: Define GPU pipelines and scenes using familiar TSX syntax
- **State-driven Design**: Explicit state transitions with Rustate for predictable behavior
- **Modern UI**: Tailwind CSS styling for overlay UI elements
- **VR Support**: A-Frame integration for 3D and VR scene management

## Getting Started

TBD

## Roadmap

- [ ] Core engine state machine implementation
- [ ] Basic wgpu renderer setup
- [ ] DSL parser for TSX to Rust conversion
- [ ] Scene graph implementation
- [ ] UI overlay rendering
- [ ] Example applications
- [ ] Documentation and tutorials 