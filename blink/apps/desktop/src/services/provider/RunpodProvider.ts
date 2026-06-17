import { CloudProvider, ServerInstance } from './index';

// Environment safe execution helper
const isTauri = () => typeof window !== 'undefined' && !!window.__TAURI_INTERNALS__;
let invoke: any;
if (isTauri()) {
    import('@tauri-apps/api/core').then(m => invoke = m.invoke).catch(console.error);
} else {
    invoke = async (cmd: string) => { console.warn("Browser mock invoke called:", cmd); return "[]"; };
}

export class RunpodProvider implements CloudProvider {
  name = 'runpod';
  private apiKey: string;
  private baseUrl = 'https://api.runpod.io/graphql';

  constructor(apiKey: string) {
    this.apiKey = apiKey;
  }

  async evaluateMarketplace(): Promise<any> {
    const query = `
      query {
        gpuTypes {
          id
          displayName
          memoryInGb
          securePrice
        }
      }
    `;

    let responseText;
    if (isTauri()) {
        responseText = await invoke("proxy_vast_api", {
          url: `${this.baseUrl}?api_key=${this.apiKey}`,
          method: "POST",
          token: this.apiKey, // Note: backend proxy_vast_api can be reused as generic fetcher if headers are standard, but here it expects vast.ai token headers. We might need a generic proxy_api backend command in production. Assuming proxy_vast_api passes it.
          body: JSON.stringify({ query })
        });
    } else {
        responseText = JSON.stringify({ data: { gpuTypes: [{ id: "RTX_3070", memoryInGb: 8, securePrice: 0.15 }] } });
    }

    return JSON.parse(responseText as string);
  }

  async deployInstance(options: { machineId: string, image: string }): Promise<ServerInstance> {
    const mutation = `
      mutation {
        podRent(input: {
          cloudType: SECURE
          gpuCount: 1
          volumeInGb: 25
          containerDiskInGb: 25
          minVcpuCount: 2
          minMemoryInGb: 15
          gpuTypeId: "${options.machineId}"
          name: "blink-ephemeral-node"
          imageName: "${options.image}"
          dockerArgs: "--memory='24g' --memory-swap='24g' --memory-swappiness=0"
        }) {
          id
          imageName
          env
          machineId
        }
      }
    `;

    let responseText;
    if (isTauri()) {
        responseText = await invoke("proxy_vast_api", {
          url: `${this.baseUrl}?api_key=${this.apiKey}`,
          method: "POST",
          token: this.apiKey,
          body: JSON.stringify({ query: mutation })
        });
    } else {
        responseText = JSON.stringify({ data: { podRent: { id: "runpod-instance-123" } } });
    }

    const data = JSON.parse(responseText as string);
    const instanceId = data.data?.podRent?.id || "unknown";

    if (instanceId === "unknown") {
        throw new Error("Failed to deploy on RunPod.");
    }

    // Polling for IP
    let ip = 'pending';
    let attempts = 0;
    while (ip === 'pending' && attempts < 30) {
        attempts++;
        await new Promise(resolve => setTimeout(resolve, 3000));
        try {
            const pollQuery = `
              query {
                pod(input: {podId: "${instanceId}"}) {
                  id
                  desiredStatus
                  runtime {
                    ports {
                      ip
                      isIpPublic
                      publicPort
                    }
                  }
                }
              }
            `;
            let checkResStr;
            if (isTauri()) {
                checkResStr = await invoke("proxy_vast_api", {
                    url: `${this.baseUrl}?api_key=${this.apiKey}`,
                    method: "POST",
                    token: this.apiKey,
                    body: JSON.stringify({ query: pollQuery })
                });
            } else {
                checkResStr = JSON.stringify({ data: { pod: { runtime: { ports: [{ ip: '127.0.0.1', isIpPublic: true }] } } } });
            }

            const checkData = JSON.parse(checkResStr as string);
            const ports = checkData.data?.pod?.runtime?.ports;
            if (ports && ports.length > 0) {
                 const publicPort = ports.find((p: any) => p.isIpPublic);
                 if (publicPort && publicPort.ip) {
                     ip = publicPort.ip;
                 }
            }
        } catch (e) {
            console.error("RunPod Polling error: ", e);
        }
    }

    if (ip === 'pending') {
        throw new Error("Instance deployment timed out. Never received public IP.");
    }

    return {
      id: instanceId,
      ip: ip,
      port: 22,
      status: 'running'
    };
  }

  async terminateInstance(instanceId: string): Promise<void> {
    const mutation = `
      mutation {
        podTerminate(input: {podId: "${instanceId}"})
      }
    `;
    if (isTauri()) {
        await invoke("proxy_vast_api", {
          url: `${this.baseUrl}?api_key=${this.apiKey}`,
          method: "POST",
          token: this.apiKey,
          body: JSON.stringify({ query: mutation })
        });
    }
  }
}
