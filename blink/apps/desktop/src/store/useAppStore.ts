import { create } from 'zustand';

export interface MarketplaceNode {
    id: string;
    provider: 'vastai' | 'runpod' | 'tensordock';
    status: 'provisioning' | 'running' | 'terminating' | 'offline';
    ipAddress?: string;
    port?: number;
    gpuModel: string;
    vram: number;
    costPerHour: number;
}

interface AppState {
    nodes: MarketplaceNode[];
    apiKey: string;
    setApiKey: (key: string) => void;
    addNode: (node: MarketplaceNode) => void;
    updateNodeStatus: (id: string, status: MarketplaceNode['status']) => void;
}

export const useAppStore = create<AppState>((set) => ({
    nodes: [],
    apiKey: '',
    setApiKey: (key) => set({ apiKey: key }),
    addNode: (node) => set((state) => ({ nodes: [...state.nodes, node] })),
    updateNodeStatus: (id, status) => set((state) => ({
        nodes: state.nodes.map(n => n.id === id ? { ...n, status } : n)
    }))
}));
