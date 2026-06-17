export interface HandshakeRequest {
    public_key: string; // Base64 encoded
}

export interface HandshakeResponse {
    public_key: string; // Base64 encoded
}

export interface EncryptedPayload {
    nonce: string; // Base64 encoded (12 bytes)
    ciphertext: string; // Base64 encoded
}

export interface DecryptedEnvelope {
    type: 'PROMPT_EXECUTION' | 'CREDENTIAL_INJECTION' | 'TEARDOWN' | 'EMBEDDING_REQUEST';
    session_id: string;
    payload: string; // JSON string depending on type
}

export interface PromptExecutionPayload {
    context: string;
    prompt: string;
    mode: 'standard' | 'multi-agent';
}

export interface CredentialInjectionPayload {
    vast_token: string;
    vast_instance_id: string;
}

export interface ServerSentEventPayload {
    nonce: string;
    ciphertext: string;
}

export interface GraphData {
    subject?: string;
    predicate?: string;
    object?: string;
}

export interface CombinedResponse {
    response: string;
    graph: string; // JSON string of GraphData
    vector: number[];
}
