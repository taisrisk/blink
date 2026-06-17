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

export interface DeploymentConfig {
    provider: 'vastai';
    maxCostPerHour: number;
    minVram: number;
    diskSpace: number;
    image: string;
}

export interface SessionConfig {
    sessionId: string;
    nodeId: string;
    mode: 'standard' | 'multi-agent';
}

export interface DocumentChunk {
    id: string;
    text: string;
    embedding: number[];
    metadata: Record<string, any>;
}
