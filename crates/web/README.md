# GFTD Web Frontend

This crate implements a web frontend for the GFTD Render Engine using Sycamore 0.8.

## Overview

The web frontend provides a browser-based UI for interacting with the GFTD Render Engine. It uses:

- Sycamore 0.8.x for reactive UI components
- WebAssembly (WASM) for running Rust code in the browser
- Integration with the GFTD core engine and UI components

## Components

The implementation includes the following UI components:

- **ListView**: A scrollable list of items with customizable styling
- **Container**: A flexible container for organizing UI elements
- **Text**: Text elements with customizable styling
- **Modal**: Modal dialog for displaying important information or collecting user input

## Development

### Prerequisites

- Rust 1.86.0 or later
- wasm-pack for WebAssembly compilation
- Basic web server for testing

### Building

To build the WebAssembly package:

```bash
cd crates/web
wasm-pack build --target web
```

### Running

To run the development server:

```bash
# From the project root
cd crates/web
python -m http.server 8000
```

Then navigate to `http://localhost:8000` in your browser.

## Integration with GFTD Engine

This web frontend serves as a demonstration of how the GFTD UI components can be used with a reactive web framework like Sycamore. The components in this crate are Sycamore versions of the native GFTD UI components defined in the `hokusai-ui` crate.

## Notes

- Using Sycamore version 0.8.x as specified in the project requirements
- The implementation follows the component structure of the GFTD UI framework 