// ========================== public
export interface HealthResponse {
    status: String;
}
export type ElectionStatus = 'draft' | 'open' | 'paused' | 'closed';

export interface ElectionSettings {
    id: number;
    status: ElectionStatus;
    start_at: String | null;
    end_at: String | null;
    updated_at: String;
    publish_results: boolean;
}

export interface Candidate {
    id: number;
    number: number;
    leader: String;
    co_leader: String;
    photo_url: String | null;
    tagline: String | null;
    vision: String | null;
    mission: String | null;
    created_at: String;
}
export interface CandidateResult {
    candidate_id: number;
    number: number;
    leader: String;
    co_leader: String;
    votes_count: number;
}
export interface ResultResponse {
    total_votes: number;
    results: Array<CandidateResult>
}


// ===================  VOTER
export interface VoterPublic {
    name: String;
    class_name: String;
    has_voted: boolean;
    voted_at: String | null;
}

export interface VoterLoginRequest {
    nis: String;
    birthday: String;
}

export interface VoterLoginResponse {
    token: String;
    voter: VoterPublic;
}

export interface VoterRequest {
     candidate_id: number;
}

export interface VoterResponse {
    status: String;
    voted_at: String;
}

// ================== ADMIN

export interface AdminPublic {
    username: String;
}
export interface AdminLoginRequest {
    username: String;
    password: String;
}
export interface AdminLoginResponse {
    token: String;
    admin: AdminPublic;
}
export interface UpdateElectionSettingsRequest {
    status: String;
    start_at: String | null;
    end_at: String | null;
    publish_results: boolean;
}

// ========= err
export interface ApiErrorBody {
    error: String;
}