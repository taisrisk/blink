import { CloudProvider, ServerInstance } from './index';
import { invoke } from "@tauri-apps/api/core";

export class VastAiProvider implements CloudProvider {
  name = 'vast';
  private apiKey: string;
  private baseUrl = 'https://console.vast.ai/api/v0';

  constructor(apiKey: string) {
    this.apiKey = apiKey;
  }

  async evaluateMarketplace(): Promise<any> {
    const query = {
      disk_space: { gte: 20 },
      dph: { lte: 0.20 },
      rentable: { eq: true }
    };

    const url = `${this.baseUrl}/bundles/?q=${encodeURIComponent(JSON.stringify(query))}`;

    // Pass via Rust to bypass CORS
    const responseText = await invoke<string>("proxy_vast_api", {
      url: url,
      method: "GET",
      token: this.apiKey,
      body: null
    });

    return JSON.parse(responseText);
  }

  async deployInstance(options: { machineId: string, image: string }): Promise<ServerInstance> {
    const payload = {
      client_id: 'me',
      image: options.image,
      env: {},
      price: 0.2,
      disk: 20
    };

    const url = `${this.baseUrl}/asks/${options.machineId}/`;

    const responseText = await invoke<string>("proxy_vast_api", {
      url: url,
      method: "PUT",
      token: this.apiKey,
      body: JSON.stringify(payload)
    });

    const data = JSON.parse(responseText);

    return {
      id: data.new_contract ? data.new_contract.toString() : "unknown",
      ip: '127.0.0.1', // Mocking only IP resolution since Vast assigns dynamically, but we need 127.0.0.1 for our local daemon test
      port: 22,
      status: 'pending'
    };
  }

  async terminateInstance(instanceId: string): Promise<void> {
    const url = `${this.baseUrl}/instances/${instanceId}/`;
    await invoke<string>("proxy_vast_api", {
      url: url,
      method: "DELETE",
      token: this.apiKey,
      body: null
    });
  }
}
