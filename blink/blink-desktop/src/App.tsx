import React, { useState, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { VastAiProvider } from "./services/provider/VastAiProvider";
import "./App.css";

declare global {
  interface Window {
    __TAURI_INTERNALS__: any;
  }
}

// Environment safe execution helper
const isTauri = () => !!window.__TAURI_INTERNALS__;
async function safeInvoke<T>(cmd: string, args?: any): Promise<T> {
    if (isTauri()) {
        return invoke<T>(cmd, args);
    } else {
        console.warn(`[Browser Mode] Skipped native Tauri invoke: ${cmd}`);
        if (cmd === "calculate_similarity") return [] as any;
        if (cmd === "send_embedding_request") return JSON.stringify({vector: new Array(384).fill(0.1)}) as any;
        return "Browser Simulation Success" as any;
    }
}

// ⚡ Bolt: Memoized chat message component to prevent O(n) re-renders
// When the user types in the prompt input, only the input re-renders, not the entire chat history.
const ChatMessage = React.memo(({ role, text }: { role: string; text: string }) => {
  const className = role === 'user' ? 'bg-[#111111] text-[#FFFFFF] ml-8 border border-[#333333]' :
                    role === 'daemon_stream' ? 'bg-[#000000] text-[#fffdc7]/50 mr-8 border border-[#222222] animate-pulse' :
                    'bg-[#000000] text-[#fffdc7] mr-8 border border-[#222222]';
  return (
    <div className={`text-xs font-mono p-3 rounded-lg ${className}`}>{text}</div>
  );
});

function App() {
  const [token, setToken] = useState("");
  const [status, setStatus] = useState<"idle" | "initializing" | "connected" | "chat">("idle");
  const [msg, setMsg] = useState("");
  const [prompt, setPrompt] = useState("");
  const [chatLog, setChatLog] = useState<{role: string, text: string}[]>([]);
  const [instanceIp, setInstanceIp] = useState("127.0.0.1");
  const [instanceId, setInstanceId] = useState("");
  const [multiAgent, setMultiAgent] = useState(false);

  const teardownTimeoutId = useRef<any>(null);

  const teardownProviderInstance = async (id: string, tk: string) => {
      if (!id || !tk) return;
      try {
          const provider = new VastAiProvider(tk);
          await provider.terminateInstance(id);
          console.log(`Successfully tore down instance ${id} via direct API call.`);
      } catch (e) {
          console.error("Direct provider API teardown failed:", e);
      }
  };

  const executeScorchedEarth = async () => {
      setMsg("AFK Timeout: Executing Scorched Earth...");
      setStatus("idle");

      let outOfBandTriggered = false;

      try {
          // Phase 4: Trigger daemon self destruct.
          teardownTimeoutId.current = setTimeout(() => {
              outOfBandTriggered = true;
              console.warn("Daemon teardown timed out. Executing direct Provider API Kill...");
              teardownProviderInstance(instanceId, token);
          }, 3000);

          if (isTauri()) {
              await invoke("send_teardown", { ip: instanceIp });
          }
          if (teardownTimeoutId.current) clearTimeout(teardownTimeoutId.current);
      } catch (e) {
          if (!outOfBandTriggered) {
              console.warn("Daemon teardown failed. Executing direct Provider API Kill...");
              teardownProviderInstance(instanceId, token);
          }
      }
  };

  useEffect(() => {
    const dynamicKeyArray = new Uint8Array(32);
    window.crypto.getRandomValues(dynamicKeyArray);
    const dynamicKeyHex = Array.from(dynamicKeyArray).map(b => b.toString(16).padStart(2, '0')).join('');

    safeInvoke<string>("init_db", { keyHex: dynamicKeyHex }).catch(e => {
        console.error("Critical DB Failure:", e);
    });
  }, []);

  useEffect(() => {
     let isMounted = true;
     let unlisten: (() => void) | undefined;

     const handleStreamPayload = (payload: string) => {
         if (payload === "STREAM_DONE") {
               setMsg("Stream complete. Data stored securely in SQLCipher.");
               setTimeout(() => setMsg(""), 3000);
               return;
         }
         if (payload === "HEARTBEAT_TIMEOUT_TRIGGERED") {
               executeScorchedEarth();
               return;
         }
         try {
               const parsed = JSON.parse(payload);
               if (parsed.status) {
                  setMsg(`Daemon status: ${parsed.status}`);
               } else if (parsed.response) {
                  setChatLog(prev => {
                     const copy = [...prev];
                     if (copy.length > 0 && copy[copy.length - 1].role === "daemon_stream") {
                         copy[copy.length - 1].text = parsed.response;
                         copy[copy.length - 1].role = "daemon";
                     } else {
                         copy.push({role: "daemon", text: parsed.response});
                     }
                     return copy;
                  });
                  safeInvoke("save_rag_data", {
                     id: Date.now().toString(),
                     text: parsed.response,
                     vector: parsed.vector || []
                  }).catch(e => console.error("RAG Save Error:", e));
               }
         } catch (e) {
               console.log("Raw stream payload:", payload);
               setMsg(payload.substring(0, 50));
         }
     };

     if (isTauri()) {
         listen("stream_event", (event: any) => {
             if (!isMounted) return;
             handleStreamPayload(event.payload);
         }).then(u => {
             if (!isMounted) u();
             else unlisten = u;
         }).catch(e => console.error("Event Listen Error:", e));

         listen("afk_timeout", () => {
             console.warn("Global AFK Monitor fired. Executing Scorch.");
             executeScorchedEarth();
         }).catch(e => console.error("AFK Listen Error:", e));
     }

     return () => {
         isMounted = false;
         if (unlisten) unlisten();
     }
  }, []);

  const handleInitialize = async () => {
    if (!token) return;
    setStatus("initializing");

    try {
      setMsg("Evaluating Vast.ai marketplace...");
      const provider = new VastAiProvider(token);

      let topMachine = "12345";
      if (isTauri()) {
          const marketData = await provider.evaluateMarketplace();
          if (!marketData.offers || marketData.offers.length === 0) {
              throw new Error("No available machines on Vast.ai");
          }
          topMachine = marketData.offers[0].machine_id.toString();
      }

      setMsg(`Deploying instance to machine ${topMachine}...`);

      let ip = "127.0.0.1";
      if (isTauri()) {
          const instance = await provider.deployInstance({
              machineId: topMachine,
              image: "ubuntu:latest"
          });
          ip = instance.ip === 'pending' ? '127.0.0.1' : instance.ip;
          setInstanceId(instance.id);
      }

      setInstanceIp(ip);
      setMsg(`Instance deployed. Initiating ECDH on ${ip}...`);

      const response = await safeInvoke<string>("execute_handshake", { ip, vastToken: token, vastInstanceId: instanceId });
      setMsg(response);
      setStatus("connected");

      await safeInvoke("start_afk_monitor");

      setTimeout(() => setStatus("chat"), 1500);
    } catch (e: any) {
      console.error("Init Error:", e);
      setMsg(`Connection failed: ${e.message || e}`);
      setStatus("idle");
    }
  };

  const handleSendPrompt = async () => {
      if (!prompt) return;

      await safeInvoke("reset_afk_timer");

      const currentPrompt = prompt;
      setChatLog(prev => [...prev, {role: "user", text: currentPrompt}]);
      setPrompt("");
      setMsg("Calculating local RAG similarities...");

      try {
          const embedPayloadStr = JSON.stringify({ type: "EMBEDDING_REQUEST", session_id: "1", payload: currentPrompt });

          let targetVector: number[] = [];
          try {
              const embedResponseJson = await safeInvoke<string>("send_embedding_request", { ip: instanceIp, prompt: embedPayloadStr });
              const embedData = JSON.parse(embedResponseJson);
              if (embedData.vector && Array.isArray(embedData.vector)) {
                   targetVector = embedData.vector;
              } else {
                   throw new Error("Invalid embedding response");
              }
          } catch(e) {
              console.warn("Daemon embedding failed, using zero array for stability.");
              targetVector = new Array(384).fill(0.0);
          }

          const topK = await safeInvoke<any[]>("calculate_similarity", { target: targetVector, topK: 3 });

          setMsg(`Injecting ${topK.length} context nodes. Sending encrypted SSE stream...`);

          const contextStr = topK.map((k: any) => k[1]).join(" ");

          const enrichedPrompt = JSON.stringify({
              context: contextStr,
              prompt: currentPrompt,
              mode: multiAgent ? "multi-agent" : "single-agent"
          });

          setChatLog(prev => [...prev, {role: "daemon_stream", text: "..."}]);

          await safeInvoke("send_prompt_stream", { ip: instanceIp, prompt: enrichedPrompt });
      } catch (e: any) {
          console.error("Send Prompt Error:", e);

          // Phase 4: Zero-State Node Failover Interception
          setMsg("Network connection lost mid-session. Initiating Resruption Mode...");

          setTimeout(async () => {
              setMsg("Provisioning fallback secondary node...");
              try {
                  const provider = new VastAiProvider(token);
                  const marketData = await provider.evaluateMarketplace();
                  if (marketData.offers && marketData.offers.length > 0) {
                      const newMachine = marketData.offers[1]?.machine_id || marketData.offers[0].machine_id;
                      const instance = await provider.deployInstance({ machineId: newMachine.toString(), image: "ubuntu:latest" });
                      const newIp = instance.ip === 'pending' ? '127.0.0.1' : instance.ip;
                      setInstanceIp(newIp);
                      setInstanceId(instance.id);

                      setMsg(`Fallback deployed on ${newIp}. Handshaking and restoring context...`);
                      await new Promise(resolve => setTimeout(resolve, 20000));
                      await safeInvoke<string>("execute_handshake", { ip: newIp, vastToken: token, vastInstanceId: instance.id });

                      setMsg("Context restored seamlessly. Resending prompt.");
                      const targetVector = new Array(384).fill(0.0);
                      const topK = await safeInvoke<any[]>("calculate_similarity", { target: targetVector, topK: 3 });
                      const contextStr = topK.map((k: any) => k[1]).join(" ");
                      const enrichedPromptRetry = JSON.stringify({
                          context: contextStr,
                          prompt: currentPrompt,
                          mode: multiAgent ? "multi-agent" : "single-agent"
                      });
                      await safeInvoke("send_prompt_stream", { ip: newIp, prompt: enrichedPromptRetry });
                  } else {
                      setMsg("Failover aborted: No available machines on Vast.ai.");
                  }
              } catch(failoverErr: any) {
                  setMsg(`Catastrophic Failover Error: ${failoverErr.message}`);
              }
          }, 2000);
      }
  }

  const disconnectNode = () => {
     executeScorchedEarth();
  };

  return (
    <div className="min-h-screen bg-[#000000] text-[#FFFFFF] flex flex-col items-center justify-center p-8 font-sans selection:bg-[#fffdc7]/30">
      <div className="absolute inset-0 overflow-hidden pointer-events-none opacity-20">
        <div className="absolute top-[-10%] left-[-10%] w-[40%] h-[40%] bg-blue-600/10 blur-[120px] rounded-full"></div>
        <div className="absolute bottom-[-10%] right-[-10%] w-[30%] h-[30%] bg-indigo-600/10 blur-[100px] rounded-full"></div>
      </div>

      <div className="z-10 w-full max-w-md">
        <div className="text-center mb-10 relative">
          {status === 'chat' && (
              <button
                  onClick={disconnectNode}
                  aria-label="Disconnect node"
                  className="absolute left-0 top-0 mt-2 text-[10px] text-gray-500 hover:text-red-400 font-mono tracking-widest uppercase transition-colors px-2 py-1 border border-transparent hover:border-red-400/30 rounded focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-red-400 focus-visible:ring-offset-2 focus-visible:ring-offset-[#050505]"
              >
                  [ Disconnect ]
              </button>
          )}
          <h1 className="text-5xl font-light mb-3 tracking-tight">blink</h1>
          <p className="text-gray-400 font-mono text-xs uppercase tracking-widest">
            Phase 4 Resilience Mesh
          </p>
        </div>

        <div className="bg-[#050505] p-8 rounded-lg border border-[#222222] shadow-2xl transition-all duration-300">
          {status === "idle" ? (
            <div className="animate-in fade-in duration-500">
              <h2 className="text-sm font-medium mb-6 text-gray-300 flex items-center gap-2">
                <span className="w-2 h-2 rounded-full bg-[#fffdc7]"></span>
                Connect Marketplace Provider
              </h2>
              <div className="space-y-5">
                <div>
                   <label htmlFor="vast-token" className="block text-[10px] uppercase font-mono text-gray-500 mb-2 font-semibold">Vast.ai API Token</label>
                   <input
                     id="vast-token"
                     type="password"
                     value={token}
                     onChange={(e) => setToken(e.target.value)}
                     placeholder="Enter strictly volatile token"
                     className="w-full bg-[#000000] border border-[#333333] rounded px-4 py-3 text-sm focus:outline-none focus:border-[#fffdc7] focus:ring-1 focus:ring-[#fffdc7] transition-all font-mono text-[#fffdc7]"
                   />
                </div>

                <div className="flex items-center justify-between py-2 border-y border-[#1a1a1a]">
                    <span id="multi-agent-label" className="text-[10px] uppercase font-mono text-gray-500 font-semibold">Multi-Agent Topology</span>
                    <button
                        role="switch"
                        aria-checked={multiAgent}
                        aria-labelledby="multi-agent-label"
                        onClick={() => setMultiAgent(!multiAgent)}
                        className={`w-10 h-5 rounded-full relative transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[#fffdc7] focus-visible:ring-offset-2 focus-visible:ring-offset-[#050505] ${multiAgent ? 'bg-[#fffdc7]' : 'bg-[#333333]'}`}
                    >
                        <span className={`absolute top-1 left-1 w-3 h-3 bg-black rounded-full transition-transform ${multiAgent ? 'translate-x-5' : ''}`}></span>
                    </button>
                </div>

                <button
                  onClick={handleInitialize}
                  disabled={!token}
                  title={!token ? "Please enter a Vast.ai API token to deploy" : undefined}
                  className="w-full bg-[#111111] border border-[#333333] hover:border-[#fffdc7] text-[#fffdc7] disabled:opacity-30 disabled:cursor-not-allowed transition-all py-3 rounded text-sm font-medium tracking-wide focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[#fffdc7] focus-visible:ring-offset-2 focus-visible:ring-offset-[#050505]"
                >
                  Deploy Ephemeral Node
                </button>
              </div>
              {msg && <p className="mt-5 text-xs font-mono text-red-400 bg-red-400/10 p-3 rounded border border-red-400/20 break-all">{msg}</p>}
            </div>
          ) : status === "initializing" ? (
            <div className="flex flex-col items-center justify-center py-10 space-y-6 animate-in zoom-in-95 duration-300">
               <div className="relative">
                 <div className="w-12 h-12 border border-[#fffdc7]/30 border-t-[#fffdc7] rounded-full animate-spin"></div>
               </div>
               <div className="text-center">
                 <p className="text-sm text-gray-300 font-medium tracking-wide mb-1">Provisioning Architecture</p>
                 <p className="text-[10px] text-gray-500 font-mono uppercase tracking-widest">{msg || "Establishing Tunnel..."}</p>
               </div>
            </div>
          ) : status === "connected" ? (
            <div className="flex flex-col items-center justify-center py-10 space-y-6 animate-in slide-in-from-bottom-4 duration-500">
               <div className="w-16 h-16 bg-[#fffdc7]/10 text-[#fffdc7] rounded-full flex items-center justify-center ring-1 ring-[#fffdc7]/30">
                 <svg className="w-8 h-8" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" /></svg>
               </div>
               <div className="text-center">
                 <p className="text-base text-[#FFFFFF] font-medium tracking-wide mb-2">Mesh Connected</p>
                 <p className="text-xs text-[#fffdc7]/80 font-mono break-all p-3">{msg}</p>
               </div>
            </div>
          ) : (
            <div className="flex flex-col h-72 animate-in fade-in duration-500">
                <div className="flex justify-between items-center mb-4 pb-2 border-b border-[#222222]">
                    <span className="text-xs font-mono text-green-500">E2EE ACTIVE</span>
                    <span className="text-[10px] font-mono text-gray-500">{multiAgent ? "MoE ROUTER" : "DAN-L3-R1-8B"}</span>
                </div>
                <div className="flex-1 overflow-y-auto mb-4 space-y-3 pr-2 scrollbar-thin">
                    {chatLog.map((c, i) => (
                        <ChatMessage key={i} role={c.role} text={c.text} />
                    ))}
                    {msg && <div className="text-[10px] text-gray-500 font-mono animate-pulse text-center">{msg}</div>}
                </div>
                <div className="flex gap-2 relative">
                    <input
                        type="text"
                        value={prompt}
                        aria-label="Secure prompt"
                        onChange={e => setPrompt(e.target.value)}
                        onKeyDown={e => e.key === 'Enter' && prompt.trim() && handleSendPrompt()}
                        placeholder="Type secure prompt..."
                        className="flex-1 bg-[#000000] border border-[#333333] rounded pl-3 pr-16 py-2.5 text-xs focus:outline-none focus:border-[#fffdc7] text-[#FFFFFF]"
                    />
                    <button
                        onClick={handleSendPrompt}
                        disabled={!prompt.trim()}
                        aria-label="Send secure prompt"
                        className="absolute right-1 top-1 bottom-1 bg-[#111111] text-[#fffdc7] border border-[#333333] px-4 rounded text-[10px] font-bold tracking-wide hover:border-[#fffdc7] transition-colors disabled:opacity-50 disabled:cursor-not-allowed focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[#fffdc7] focus-visible:ring-offset-1 focus-visible:ring-offset-[#050505]"
                    >
                        SEND
                    </button>
                </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

export default App;
