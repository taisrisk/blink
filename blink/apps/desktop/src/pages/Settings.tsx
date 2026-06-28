import { useState } from 'react';
import { useAppStore } from '../store/useAppStore';

export default function Settings() {
    const { apiKey, setApiKey } = useAppStore();
    const [showPurgeConfirm, setShowPurgeConfirm] = useState(false);

    const handlePurge = () => {
        // Mock purge logic
        console.log("Local RAG Database purged.");
        setShowPurgeConfirm(false);
    };

    return (
        <div className="p-8 text-white h-full bg-[#0a0a0a]">
            <h1 className="text-3xl font-bold mb-6 text-[#fffdc7]">Settings</h1>

            <div className="max-w-2xl space-y-8">
                <section className="bg-[#151515] p-6 rounded-xl border border-[#2a2a2a]">
                    <h2 className="text-xl font-bold mb-4">Marketplace Providers</h2>

                    <div className="space-y-4">
                        <div>
                            <label htmlFor="vast-api-key" className="block text-sm font-medium text-gray-400 mb-2">
                                Vast.ai API Key
                            </label>
                            <input
                                id="vast-api-key"
                                type="password"
                                value={apiKey}
                                onChange={(e) => setApiKey(e.target.value)}
                                placeholder="Enter Vast.ai API Key..."
                                className="w-full bg-[#0a0a0a] border border-[#333] rounded-lg px-4 py-2 text-white focus:outline-none focus:border-[#fffdc7] transition-colors focus-visible:ring-2 focus-visible:ring-[#fffdc7] focus-visible:outline-none"
                            />
                            <p className="mt-2 text-xs text-gray-500">
                                This key remains exclusively on your device. It is securely encrypted and injected into the remote node strictly for the scorched-earth self-destruct cycle.
                            </p>
                        </div>
                    </div>
                </section>

                <section className="bg-[#151515] p-6 rounded-xl border border-[#2a2a2a]">
                    <h2 className="text-xl font-bold mb-4 text-red-500">Danger Zone</h2>
                    {!showPurgeConfirm ? (
                        <button
                            onClick={() => setShowPurgeConfirm(true)}
                            className="bg-red-500/10 text-red-500 border border-red-500/20 px-4 py-2 rounded-lg hover:bg-red-500/20 transition-colors focus-visible:ring-2 focus-visible:ring-red-500 focus-visible:outline-none"
                        >
                            Purge Local RAG Database
                        </button>
                    ) : (
                        <div className="flex items-center gap-4 bg-red-950/30 p-4 rounded-lg border border-red-500/20">
                            <span className="text-red-400 font-medium">Are you sure? This cannot be undone.</span>
                            <div className="flex gap-2">
                                <button
                                    onClick={handlePurge}
                                    className="bg-red-500 text-white px-4 py-2 rounded-lg hover:bg-red-600 transition-colors focus-visible:ring-2 focus-visible:ring-red-500 focus-visible:outline-none font-bold"
                                >
                                    Yes, Purge
                                </button>
                                <button
                                    onClick={() => setShowPurgeConfirm(false)}
                                    className="bg-[#222] text-gray-300 px-4 py-2 rounded-lg hover:bg-[#333] transition-colors focus-visible:ring-2 focus-visible:ring-gray-400 focus-visible:outline-none"
                                >
                                    Cancel
                                </button>
                            </div>
                        </div>
                    )}
                </section>
            </div>
        </div>
    );
}
