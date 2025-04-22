# Hokusai Engine Examples

This directory contains examples for the Hokusai rendering engine.

## Available Examples

- **Basic**: Simple example showing initialization of the engine
- **Desktop**: Example of a desktop application using the core engine
- **Triangle**: Renders a basic triangle using the renderer
- **UI Example**: Demonstrates rendering TSX components with CSS and Tailwind

## UI Example

The UI Example demonstrates how Hokusai can render UI components defined in TSX with Tailwind CSS styling.

### Components

- **TSX Parser**: Parses TSX components into a structure that can be rendered
- **Tailwind Processor**: Processes Tailwind classes into CSS properties
- **UI Renderer**: Renders the component with the processed styles

### Running the Example

To run the UI example:

```bash
cargo run --example ui_example --features ui
```

### Sample Component

The example uses a sample TSX component defined in `src/ui_example/sample_component.tsx`:

```tsx
export default function HokusaiCard() {
  return (
    <div className="flex flex-col items-center justify-center h-screen bg-gray-100">
      <div className="p-6 max-w-sm mx-auto bg-white rounded-xl shadow-md flex items-center space-x-4">
        <div className="flex-shrink-0">
          <img className="h-12 w-12" src="logo.svg" alt="Hokusai Logo" />
        </div>
        <div>
          <div className="text-xl font-medium text-black">Hokusai Renderer</div>
          <p className="text-gray-500">A TSX + Tailwind Example</p>
        </div>
      </div>
      <button 
        className="mt-4 px-4 py-2 bg-blue-500 text-white rounded hover:bg-blue-700 transition-colors">
        Click me
      </button>
    </div>
  )
}
```

### Implementation Details

This example demonstrates:

1. **TSX Parsing**: Converting JSX-style syntax to a component structure
2. **Tailwind Processing**: Converting Tailwind classes to CSS properties
3. **CSS Styling**: Applying both Tailwind and custom CSS styles
4. **Component Rendering**: Rendering the component with proper styling

Note that this is a simplified implementation for demonstration purposes. A complete implementation would:

- Use a proper parser like swc for TSX parsing
- Include the full Tailwind CSS utility library
- Have a more robust rendering system integrated with the Hokusai engine

## Future Enhancements

Planned enhancements for the UI rendering system:

- Event handling for interactive components
- Component lifecycle management
- State management integration
- Animation support
- Fully integrated Tailwind CSS compiler 