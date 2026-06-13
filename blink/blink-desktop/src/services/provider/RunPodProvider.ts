import { CloudProvider, ServerInstance } from './index';

export class RunPodProvider implements CloudProvider {
  name = 'runpod';
  private apiKey: string;
  private baseUrl = 'https://api.runpod.io/graphql';

  constructor(apiKey: string) {
    this.apiKey = apiKey;
  }

  async evaluateMarketplace(): Promise<any> {
    // Skeleton implementation using baseUrl and apiKey to avoid ts errors
    return Promise.resolve({ nodes: [], url: this.baseUrl, key: this.apiKey });
  }

  async deployInstance(_options: any): Promise<ServerInstance> {
    // Skeleton implementation
    return Promise.resolve({
      id: 'rp-mock-id',
      ip: '0.0.0.0',
      port: 22,
      status: 'pending'
    });
  }

  async terminateInstance(_instanceId: string): Promise<void> {
    // Skeleton implementation
    return Promise.resolve();
  }
}
