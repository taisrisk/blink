import "./App.css";

function App() {
  return (
    <div className="min-h-screen bg-gray-900 text-white flex flex-col items-center justify-center p-8">
      <h1 className="text-4xl font-light mb-4 tracking-wider">blink</h1>
      <p className="text-gray-400 font-mono text-sm max-w-lg text-center leading-relaxed">
        P2P Private, Stateless, Zero-Knowledge Ephemeral Inference Mesh
      </p>

      <div className="mt-12 bg-gray-800 p-6 rounded-xl border border-gray-700 w-full max-w-md shadow-2xl">
        <h2 className="text-lg font-medium mb-4 text-gray-200">Connect Marketplace</h2>
        <div className="space-y-4">
          <div>
             <label className="block text-xs font-mono text-gray-400 mb-1">Vast.ai API Token</label>
             <input type="password" placeholder="Enter strictly volatile token" className="w-full bg-gray-900 border border-gray-600 rounded px-3 py-2 text-sm focus:outline-none focus:border-blue-500 font-mono" />
          </div>
          <button className="w-full bg-blue-600 hover:bg-blue-500 transition-colors py-2 rounded text-sm font-medium tracking-wide">
            Initialize Mesh
          </button>
        </div>
      </div>
    </div>
  );
}

export default App;
