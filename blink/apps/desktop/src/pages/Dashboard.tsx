import { Link } from 'react-router-dom';
import { useAppStore } from '../store/useAppStore';

export default function Dashboard() {
    const nodes = useAppStore(state => state.nodes);

    return (
        <div className="p-8 text-white h-full bg-[#0a0a0a]">
            <h1 className="text-3xl font-bold mb-6 text-[#fffdc7]">Active Mesh</h1>

            <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
                {nodes.length === 0 ? (
                    <div className="col-span-full flex flex-col items-center justify-center py-20 border border-dashed border-[#333] rounded-xl bg-[#111] space-y-4">
                        <p className="text-gray-400">No active nodes in your mesh.</p>
                        <Link
                            to="/marketplace"
                            className="bg-[#fffdc7] text-black px-6 py-2 rounded-lg font-bold hover:bg-white transition-colors focus:outline-none focus-visible:ring-2 focus-visible:ring-white"
                        >
                            Deploy from Marketplace
                        </Link>
                    </div>
                ) : (
                    nodes.map(node => (
                        <div key={node.id} className="bg-[#151515] p-6 rounded-xl border border-[#2a2a2a] shadow-lg flex flex-col justify-between">
                            <div>
                                <div className="flex justify-between items-center mb-4">
                                    <h3 className="font-bold text-lg">{node.gpuModel}</h3>
                                    <span className={`px-3 py-1 rounded-full text-xs font-bold tracking-wider ${node.status === 'running' ? 'bg-green-900/30 text-green-400' : 'bg-yellow-900/30 text-yellow-400'}`}>
                                        {node.status.toUpperCase()}
                                    </span>
                                </div>
                                <div className="space-y-2 text-sm text-gray-400">
                                    <p>Provider: <span className="text-gray-200">{node.provider}</span></p>
                                    <p>VRAM: <span className="text-gray-200">{node.vram} GB</span></p>
                                    <p>Cost: <span className="text-gray-200">${node.costPerHour}/hr</span></p>
                                </div>
                            </div>
                        </div>
                    ))
                )}
            </div>
        </div>
    );
}
