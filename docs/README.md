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
   git clone https://github.com/yourusername/render.hokusai.co.jp.git
   ```

2. Navigate to the docs directory:
   ```
   cd render.hokusai.co.jp/docs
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
4. The site will be available at `https://yourusername.github.io/render.hokusai.co.jp`

# Hokusai - GitHub Pages Site

This directory contains the static files for the Hokusai project's GitHub Pages site. The site serves as a landing page and documentation hub for the Hokusai UI rendering engine.

## Site Structure

The site is a simple static website with the following files:

- `index.html` - Main landing page
- `styles.css` - Styling for the site
- `script.js` - Simple JavaScript for animations and interactions
- `wasm-test.html` - Basic WebAssembly demo page
- `hokusai-demo.html` - Advanced UI components demo page
- `.nojekyll` - File to disable Jekyll processing on GitHub Pages
- `wasm/` - Directory for WebAssembly modules

## Demo Pages

### Simple WASM Demo (`wasm-test.html`)

A basic demonstration of the Hokusai WebAssembly module with:
- Simple button creation
- State management
- Basic UI rendering

### Advanced UI Demo (`hokusai-demo.html`)

A more complex demonstration featuring:
- Multiple UI component types (text, cards, progress bars)
- Component styling with custom colors
- Two separate demo panels showing different aspects of the library
- Interactive controls for component management

## Deployment

The site is automatically deployed to GitHub Pages using a GitHub Actions workflow defined in `.github/workflows/gh-pages.yml`. The workflow is triggered on:

- Pushes to the `main` branch
- Pull requests to the `main` branch
- Manual dispatch from the GitHub Actions UI

## Development

To modify the site:

1. Edit files in this directory
2. Test locally by opening `index.html` in a browser
3. Commit and push your changes to the `main` branch
4. The GitHub Actions workflow will automatically deploy the updated site

## Adding WASM Components

When the Rust WASM components are ready:

1. Build the WASM modules using `wasm-pack build --target web`
2. Copy the generated files to the `docs/wasm/` directory
3. Update `index.html` to include the WASM JavaScript loader
4. Add initialization code to `script.js`

## License

This website and the Hokusai project are licensed under the MIT License. See the project root for license details. 