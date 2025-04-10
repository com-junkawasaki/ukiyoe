# GFTD UI Renderer Demo

This is a demo site showcasing the GFTD UI framework's rendering capabilities. The demo includes examples of different UI components that can be created and rendered using the GFTD UI DSL.

## Components Showcased

- **ListView**: A scrollable list view component for displaying lists of items
- **Container**: A flexible container for organizing and grouping UI elements
- **Text**: Various text elements with different styling options
- **Modal**: A modal dialog for displaying important information or gathering user input

## Actual Implementation Notes

In a real implementation, this demo would use WebAssembly (WASM) compiled from the Rust codebase to render the UI components. For this demo, we're using HTML, CSS, and JavaScript to simulate the appearance and behavior of the components that would be rendered by the WASM module.

## Setup for Development

If you want to run this demo locally:

1. Clone the repository:
   ```
   git clone https://github.com/yourusername/render.gftd.co.jp.git
   ```

2. Navigate to the docs directory:
   ```
   cd render.gftd.co.jp/docs
   ```

3. Serve the files using a local web server. For example, with Python:
   ```
   # Python 3
   python -m http.server
   
   # Python 2
   python -m SimpleHTTPServer
   ```

4. Open your browser and navigate to `http://localhost:8000`

## Building the WASM Module

In a real implementation, you would build the WASM module from the Rust codebase:

1. Make sure you have Rust and wasm-pack installed:
   ```
   curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
   ```

2. Build the WASM module:
   ```
   wasm-pack build --target web
   ```

3. Copy the generated files to the `docs/wasm` directory.

## GitHub Pages Setup

To publish this demo on GitHub Pages:

1. Push the repository to GitHub
2. Go to the repository settings
3. Under "GitHub Pages", set the source to the `docs` folder on the main branch
4. The site will be available at `https://yourusername.github.io/render.gftd.co.jp` 