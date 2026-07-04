import { useState } from 'react';
import { useAppStore } from '../store/useAppStore';

export default function Marketplace() {
    const [deploying, setDeploying] = useState(false);
    // ⚡ Bolt: Using atomic selectors prevents unnecessary component re-renders when unrelated store state changes
    const addNode = useAppStore(state => state.addNode);
    const apiKey = useAppStore(state => state.apiKey);

    const handleProvision = async () => {
        if (!apiKey) {
            alert("Please set your Vast.ai API Key in Settings first.");
            return;
        }

        setDeploying(true);
        try {
            // Talk to the actual Marketplace Manager Rust service we built
            const res = await fetch("http://127.0.0.1:8080/provision", {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({
                    api_token: apiKey,
                    image: "ubuntu:latest",
                    disk_space: 20.0
                })
            });

            const data = await res.json();

            if (data.status === 'success' || data.status === 'provisioning') {
                 addNode({
                    id: data.instance_id?.toString() || `node_${Date.now()}`,
                    provider: 'vastai',
                    status: 'provisioning',
                    gpuModel: 'RTX 3090',
                    vram: 24,
                    costPerHour: 0.25
                });
            } else {
                 alert(`Deployment failed: ${data.error}`);
            }

        } catch (e) {
            console.error(e);
            alert("Failed to connect to local Marketplace Manager.");
        } finally {
            setDeploying(false);
        }
    };

    return (
        <div className="p-8 text-white h-full bg-[#0a0a0a]">
            <h1 className="text-3xl font-bold mb-6 text-[#fffdc7]">Marketplace</h1>

            <div className="bg-[#151515] border border-[#2a2a2a] rounded-xl p-6 mb-8">
                <h2 className="text-xl font-semibold mb-2">Automated Fleet Provisioning</h2>
                <p className="text-gray-400 mb-6 text-sm">
                    Blink automatically searches across untrusted providers for the most cost-effective hardware,
                    deploys an ephemeral zero-knowledge daemon, and establishes an E2E tunnel.
                </p>

                <button
                    onClick={handleProvision}
                    disabled={deploying}
                    className="bg-[#fffdc7] text-black px-6 py-3 rounded-lg font-bold hover:bg-white transition-colors disabled:opacity-50 flex items-center gap-2"
                >
                    {deploying ? (
                        <>
                            <div className="w-4 h-4 border-2 border-black border-t-transparent rounded-full animate-spin" />
                            Deploying Node...
                        </>
                    ) : (
                        'Deploy Ephemeral Node (RTX 3090)'
                    )}
                </button>
            </div>
        </div>
    );
}
