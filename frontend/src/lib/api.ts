import type { ApiErrorBody } from "./types";

const BASE_URL = import.meta.env.VITE_API_BASE_URL ?? 'http://localhost:3000';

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