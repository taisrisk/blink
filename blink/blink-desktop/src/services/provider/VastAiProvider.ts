import { CloudProvider, ServerInstance } from './index';

export class VastAiProvider implements CloudProvider {
  name = 'vast';
  private apiKey: string;
  private baseUrl = 'https://console.vast.ai/api/v0';

  constructor(apiKey: string) {
    this.apiKey = apiKey;
  }

  private get headers() {
    return {
      'Authorization': `Bearer ${this.apiKey}`,
      'Accept': 'application/json',
      'Content-Type': 'application/json'
    };
  }

  async evaluateMarketplace(): Promise<any> {
    // Example: find RTX 3070 / RTX 5070Ti equivalents with good network
    const query = {
      disk_space: { gte: 20 },
      dph: { lte: 0.20 }, // Less than $0.20/hr
      rentable: { eq: true }
    };
    const response = await fetch(`${this.baseUrl}/bundles/?q=${encodeURIComponent(JSON.stringify(query))}`, {
      headers: this.headers
    });
    if (!response.ok) throw new Error('Vast.ai API failed');
    return await response.json();
  }

  async deployInstance(options: { machineId: string, image: string }): Promise<ServerInstance> {
    const payload = {
      client_id: 'me',
      image: options.image,
      env: {},
      price: 0.2,
      disk: 20
    };

    const response = await fetch(`${this.baseUrl}/asks/${options.machineId}/`, {
      method: 'PUT',
      headers: this.headers,
      body: JSON.stringify(payload)
    });

    if (!response.ok) throw new Error('Failed to deploy Vast.ai instance');

    const data = await response.json();
    return {
      id: data.new_contract.toString(),
      ip: 'pending', // Would be fetched via polling /instances/
      port: 22,
      status: 'pending'
    };
  }

  async terminateInstance(instanceId: string): Promise<void> {
    const response = await fetch(`${this.baseUrl}/instances/${instanceId}/`, {
      method: 'DELETE',
      headers: this.headers
    });

    if (!response.ok) throw new Error('Failed to terminate Vast.ai instance');
  }
}
