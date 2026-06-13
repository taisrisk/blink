export interface ServerInstance {
  id: string;
  ip: string;
  port: number;
  status: 'pending' | 'running' | 'stopped' | 'terminated';
}

export interface CloudProvider {
  name: string;

  /** Evaluates current marketplace pricing and available nodes matching criteria. */
  evaluateMarketplace(): Promise<any>;

  /** Spins up a new GPU instance with the specified image. */
  deployInstance(options: any): Promise<ServerInstance>;

  /** Hard terminates the instance for scorched-earth protocols. */
  terminateInstance(instanceId: string): Promise<void>;
}
