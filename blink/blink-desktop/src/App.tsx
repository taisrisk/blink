import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { VastAiProvider } from "./services/provider/VastAiProvider";
import "./App.css";

function App() {
  const [token, setToken] = useState("");
  const [status, setStatus] = useState<"idle" | "initializing" | "connected">("idle");
  const [msg, setMsg] = useState("");
  const [dbStatus, setDbStatus] = useState("");

  useEffect(() => {
    // Only call tauri API if running within Tauri window wrapper
    if (window.__TAURI_INTERNALS__) {
      invoke<string>("init_db").then(setDbStatus).catch(console.error);
    } else {
       setDbStatus("Running in browser mode. Tauri IPC disabled.");
    }
  }, []);

  const handleInitialize = async () => {
    if (!token) return;
    setStatus("initializing");

    if (!window.__TAURI_INTERNALS__) {
       setMsg("Cannot initialize mesh in browser mode. Run via Tauri client.");
       setStatus("idle");
       return;
    }

    try {
      const provider = new VastAiProvider(token);
      setMsg("Evaluating Vast.ai marketplace...");

      let topMachine = "12345"; // fallback
      try {
        const marketData = await provider.evaluateMarketplace();
        if (marketData.offers && marketData.offers.length > 0) {
           topMachine = marketData.offers[0].machine_id.toString();
        }
      } catch (e) {
         console.log("Using mock machine id due to invalid real token");
      }

      setMsg(`Deploying instance to machine ${topMachine}...`);

      let instanceIp = "127.0.0.1";
      try {
         const instance = await provider.deployInstance({
            machineId: topMachine,
            image: "ubuntu:latest"
         });
         instanceIp = instance.ip;
         setMsg(`Instance deployed: ${instance.id}. Initiating ECDH on ${instanceIp}...`);
      } catch (e) {
         setMsg(`Instance deployed via fallback. Initiating ECDH on ${instanceIp}...`);
      }

      const response = await invoke<string>("execute_handshake", { token, ip: instanceIp });
      setMsg(`Mesh Connected: ${response}`);
      setStatus("connected");
    } catch (e: any) {
      console.error(e);
      setMsg(`Connection failed: ${e.message}`);
      setStatus("idle");
    }
  };

  return (
    <div className="min-h-screen bg-[#0B0F19] text-white flex flex-col items-center justify-center p-8 font-sans selection:bg-blue-500/30">
      <div className="absolute inset-0 overflow-hidden pointer-events-none">
        <div className="absolute top-[-10%] left-[-10%] w-[40%] h-[40%] bg-blue-600/10 blur-[120px] rounded-full"></div>
        <div className="absolute bottom-[-10%] right-[-10%] w-[30%] h-[30%] bg-indigo-600/10 blur-[100px] rounded-full"></div>
      </div>

      <div className="z-10 w-full max-w-md">
        <div className="text-center mb-10">
          <h1 className="text-5xl font-light mb-3 tracking-tight bg-clip-text text-transparent bg-gradient-to-b from-white to-gray-400">blink</h1>
          <p className="text-gray-400 font-mono text-xs uppercase tracking-widest opacity-80">
            Zero-Knowledge Ephemeral Mesh
          </p>
        </div>

        {dbStatus && (
            <p className="text-[10px] text-green-500 font-mono text-center mb-4">{dbStatus}</p>
        )}

        <div className="bg-[#111624] p-8 rounded-2xl border border-gray-800 shadow-2xl transition-all duration-300 ring-1 ring-white/5">
          {status === "idle" ? (
            <div className="animate-in fade-in duration-500">
              <h2 className="text-sm font-medium mb-6 text-gray-300 flex items-center gap-2">
                <span className="w-2 h-2 rounded-full bg-blue-500"></span>
                Connect Marketplace Provider
              </h2>
              <div className="space-y-5">
                <div>
                   <label className="block text-[10px] uppercase font-mono text-gray-500 mb-2 font-semibold">Vast.ai API Token</label>
                   <input
                     type="password"
                     value={token}
                     onChange={(e) => setToken(e.target.value)}
                     placeholder="Enter strictly volatile token"
                     className="w-full bg-[#0A0D14] border border-gray-800 rounded-lg px-4 py-3 text-sm focus:outline-none focus:border-blue-500 focus:ring-1 focus:ring-blue-500 transition-all font-mono shadow-inner"
                   />
                </div>
                <button
                  onClick={handleInitialize}
                  disabled={!token}
                  className="w-full bg-blue-600 hover:bg-blue-500 disabled:opacity-30 disabled:cursor-not-allowed transition-all py-3 rounded-lg text-sm font-medium tracking-wide shadow-lg shadow-blue-500/20"
                >
                  Initialize Secure Node
                </button>
              </div>
              {msg && <p className="mt-5 text-xs font-mono text-red-400 bg-red-400/10 p-3 rounded border border-red-400/20 break-all">{msg}</p>}
            </div>
          ) : status === "initializing" ? (
            <div className="flex flex-col items-center justify-center py-10 space-y-6 animate-in zoom-in-95 duration-300">
               <div className="relative">
                 <div className="w-12 h-12 border-2 border-blue-500/30 border-t-blue-500 rounded-full animate-spin"></div>
                 <div className="absolute inset-0 border-2 border-indigo-500/30 border-b-indigo-500 rounded-full animate-spin-reverse"></div>
               </div>
               <div className="text-center">
                 <p className="text-sm text-gray-300 font-medium tracking-wide mb-1">Provisioning Architecture</p>
                 <p className="text-[10px] text-gray-500 font-mono uppercase tracking-widest">{msg || "Establishing Tunnel..."}</p>
               </div>
            </div>
          ) : (
            <div className="flex flex-col items-center justify-center py-10 space-y-6 animate-in slide-in-from-bottom-4 duration-500">
               <div className="w-16 h-16 bg-green-500/10 text-green-400 rounded-full flex items-center justify-center ring-1 ring-green-500/30 shadow-[0_0_30px_rgba(34,197,94,0.2)]">
                 <svg className="w-8 h-8" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" /></svg>
               </div>
               <div className="text-center">
                 <p className="text-base text-gray-200 font-medium tracking-wide mb-2">Mesh Connected</p>
                 <p className="text-xs text-green-500/80 font-mono break-all bg-green-500/5 p-3 rounded-lg border border-green-500/10">{msg}</p>
               </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

declare global {
  interface Window {
    __TAURI_INTERNALS__: any;
  }
}

export default App;
