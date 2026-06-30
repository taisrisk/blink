import { useState } from 'react';
import { useAppStore } from '../store/useAppStore';

export default function Settings() {
    const { apiKey, setApiKey } = useAppStore();
    const [isPurging, setIsPurging] = useState(false);

    return (
        <div className="p-8 text-white h-full bg-[#0a0a0a]">
            <h1 className="text-3xl font-bold mb-6 text-[#fffdc7]">Settings</h1>

            <div className="max-w-2xl space-y-8">
                <section className="bg-[#151515] p-6 rounded-xl border border-[#2a2a2a]">
                    <h2 className="text-xl font-bold mb-4">Marketplace Providers</h2>

                    <div className="space-y-4">
                        <div>
                            <label htmlFor="vastApiKey" className="block text-sm font-medium text-gray-400 mb-2">
                                Vast.ai API Key
                            </label>
                            <input
                                id="vastApiKey"
                                type="password"
                                value={apiKey}
                                onChange={(e) => setApiKey(e.target.value)}
                                placeholder="Enter Vast.ai API Key..."
                                className="w-full bg-[#0a0a0a] border border-[#333] rounded-lg px-4 py-2 text-white focus:outline-none focus-visible:ring-2 focus-visible:ring-[#fffdc7] transition-colors"
                            />
                            <p className="mt-2 text-xs text-gray-500">
                                This key remains exclusively on your device. It is securely encrypted and injected into the remote node strictly for the scorched-earth self-destruct cycle.
                            </p>
                        </div>
                    </div>
                </section>

                <section className="bg-[#151515] p-6 rounded-xl border border-[#2a2a2a]">
                    <h2 className="text-xl font-bold mb-4 text-red-500">Danger Zone</h2>
                    {!isPurging ? (
                        <button
                            onClick={() => setIsPurging(true)}
                            className="bg-red-500/10 text-red-500 border border-red-500/20 px-4 py-2 rounded-lg hover:bg-red-500/20 focus-visible:ring-2 focus-visible:ring-red-500 focus-visible:outline-none transition-colors"
                        >
                            Purge Local RAG Database
                        </button>
                    ) : (
                        <div className="flex items-center gap-4 bg-red-500/10 border border-red-500/20 p-4 rounded-lg">
                            <span className="text-red-500 font-medium">Are you sure?</span>
                            <button
                                onClick={() => {
                                    // Handle actual purge here
                                    setIsPurging(false);
                                }}
                                className="bg-red-500 text-white px-4 py-2 rounded-lg hover:bg-red-600 focus-visible:ring-2 focus-visible:ring-red-400 focus-visible:outline-none transition-colors"
                            >
                                Confirm Purge
                            </button>
                            <button
                                onClick={() => setIsPurging(false)}
                                className="text-gray-400 hover:text-white focus-visible:ring-2 focus-visible:ring-gray-400 focus-visible:outline-none transition-colors"
                            >
                                Cancel
                            </button>
                        </div>
                    )}
                </section>
            </div>
        </div>
    );
}
