import { useState } from 'react';
import { useAppStore } from '../store/useAppStore';

export default function Settings() {
    const { apiKey, setApiKey } = useAppStore();
    const [confirmPurge, setConfirmPurge] = useState(false);

    const handlePurge = () => {
        // Logic to purge the database
        setConfirmPurge(false);
    };

    return (
        <div className="p-8 text-white h-full bg-[#0a0a0a]">
            <h1 className="text-3xl font-bold mb-6 text-[#fffdc7]">Settings</h1>

            <div className="max-w-2xl space-y-8">
                <section className="bg-[#151515] p-6 rounded-xl border border-[#2a2a2a]">
                    <h2 className="text-xl font-bold mb-4">Marketplace Providers</h2>

                    <div className="space-y-4">
                        <div>
                            <label htmlFor="vastai-api-key" className="block text-sm font-medium text-gray-400 mb-2">
                                Vast.ai API Key
                            </label>
                            <input
                                id="vastai-api-key"
                                type="password"
                                value={apiKey}
                                onChange={(e) => setApiKey(e.target.value)}
                                placeholder="Enter Vast.ai API Key..."
                                className="w-full bg-[#0a0a0a] border border-[#333] rounded-lg px-4 py-2 text-white focus:outline-none focus:border-[#fffdc7] transition-colors focus-visible:ring-2 focus-visible:ring-[#fffdc7]"
                            />
                            <p className="mt-2 text-xs text-gray-500">
                                This key remains exclusively on your device. It is securely encrypted and injected into the remote node strictly for the scorched-earth self-destruct cycle.
                            </p>
                        </div>
                    </div>
                </section>

                <section className="bg-[#151515] p-6 rounded-xl border border-[#2a2a2a]">
                    <h2 className="text-xl font-bold mb-4 text-red-500">Danger Zone</h2>
                    {!confirmPurge ? (
                        <button
                            onClick={() => setConfirmPurge(true)}
                            className="bg-red-500/10 text-red-500 border border-red-500/20 px-4 py-2 rounded-lg hover:bg-red-500/20 transition-colors focus-visible:ring-2 focus-visible:ring-red-500 focus:outline-none"
                        >
                            Purge Local RAG Database
                        </button>
                    ) : (
                        <div className="bg-red-500/10 border border-red-500/20 p-4 rounded-lg">
                            <p className="text-red-500 mb-4 font-medium">Are you sure? This action cannot be undone.</p>
                            <div className="flex gap-4">
                                <button
                                    onClick={handlePurge}
                                    className="bg-red-600 text-white px-4 py-2 rounded-lg hover:bg-red-700 transition-colors focus-visible:ring-2 focus-visible:ring-red-500 focus:outline-none"
                                >
                                    Yes, Purge Database
                                </button>
                                <button
                                    onClick={() => setConfirmPurge(false)}
                                    className="bg-transparent text-gray-400 px-4 py-2 rounded-lg hover:text-white transition-colors focus-visible:ring-2 focus-visible:ring-gray-400 focus:outline-none"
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
