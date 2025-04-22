// Sample TSX Component for Hokusai Renderer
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
        className="mt-4 px-4 py-2 bg-blue-500 text-white rounded hover:bg-blue-700 transition-colors"
        onClick={() => console.log('Button clicked')}>
        Click me
      </button>
    </div>
  )
} 