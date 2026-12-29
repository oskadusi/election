import type { 
    ApiErrorBody,  
    ElectionSettings, 
    Candidate,
    ResultResponse,
    HealthResponse,

    VoterPublic,
    VoterLoginRequest,
    VoterLoginResponse,
    VoterRequest,
    VoterResponse,

    AdminLoginRequest,
    AdminLoginResponse,
    AdminPublic,
    UpdateElectionSettingsRequest,
    
} from "./types";

const BASE_URL = (import.meta.env.VITE_API_BASE_URL ?? 'http://localhost:3000/')
    .replace(/\/$/, '');

export class ApiError extends Error {
    status: number;
    constructor(status: number, massage: string) {
        super(massage);
        this.status = status;
    }
}

interface RequestOption {
    method?: 'GET' | 'POST' | 'PUT' | 'DELETE';
    body?: unknown;
    token?: string | null;
}

async function apiFetch<T>(path: string, options: RequestOption = {}): Promise<T> {
    const headers = new Headers();
    if (options.body !== undefined) {
        headers.set('Content-Type', 'application/json') 
    }
    if (options.token) {
        headers.set('Authorization', `Bearer ${options.token}`) 
    } 

    const res = await fetch(`${BASE_URL}${path}`,
       {
        method: options.method ?? 'GET', 
        headers,
        body: options.body !== undefined ? JSON.stringify(options.body) : undefined
       }     ) 

    if (!res.ok) {
        let msg = res.statusText || 'Request failed';
        try {
            const body = (await res.json()) as Partial<ApiErrorBody>;
            if (body.error) msg = body.error
        } catch {

        }
        throw new ApiError(res.status, msg);
    }
   return(await res.json()) as T; 
}

// ====================== GET PUBLIC
export const getSettings = () =>
    apiFetch<ElectionSettings>('/api/settings');

export const getHealth = () =>
    apiFetch<HealthResponse>('/health');

export const getCandidates = () =>
    apiFetch<Array<Candidate>>('/api/candidates');

export const getResults = () =>
    apiFetch<ResultResponse>('/api/results');


// ======================== VOTER
export const voterLogin = (payload: VoterLoginRequest) =>
    apiFetch<VoterLoginResponse>('/api/auth/login', { method: 'POST', body: payload});

export const getVoterMe = (token: string) =>
    apiFetch<VoterPublic>('/api/voter/me', { token });

export const submitVote = (token: string, payload: VoterRequest) =>
    apiFetch<VoterResponse>('/api/vote', { method: 'POST', body: payload, token });



// ========================== ADMIN
export const adminLogin = (payload: AdminLoginRequest) =>
    apiFetch<AdminLoginResponse>('/api/admin/login', { method: 'POST', body: payload });

export const getAdminMe = (token: string) =>
    apiFetch<AdminPublic>('/api/admin/me', { token });

export const updateElection = (token: string, payload: UpdateElectionSettingsRequest) => 
    apiFetch<ElectionSettings>('/api/admin/election', { method: 'PUT', body: payload, token })