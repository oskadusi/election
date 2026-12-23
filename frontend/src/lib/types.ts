// ========================== public
export interface HealthResponse {
  status: string;
  database: string;
}
export type ElectionStatus = "draft" | "open" | "paused" | "closed";
export interface ElectionSettings {
  id: number;
  status: ElectionStatus;
  start_at: string | null;
  end_at: string | null;
  updated_at: string;
  publish_results: boolean;
}
export interface Candidate {
  id: number;
  number: number;
  leader: string;
  co_leader: string;
  photo_url: string | null;
  tagline: string | null;
  vision: string | null;
  mission: string | null;
  created_at: string;
}
export interface CandidateResult {
  candidate_id: number;
  number: number;
  leader: string;
  co_leader: string;
  votes_count: number;
}
export interface ResultResponse {
  total_votes: number;
  results: Array<CandidateResult>;
}

// ===================  VOTER
export interface VoterPublic {
  name: string;
  class_name: string;
  has_voted: boolean;
  voted_at: string | null;
}
export interface VoterLoginRequest {
  nis: string;
  birthday: string;
}
export interface VoterLoginResponse {
  token: string;
  voter: VoterPublic;
}
export interface VoterRequest {
  candidate_id: number;
}
export interface VoterResponse {
  status: string;
  voted_at: string;
}


// ================= ADMIN
export interface AdminPublic {
  username: string;
}
export interface AdminLoginRequest {
  username: string;
  password: string;
}
export interface AdminLoginResponse {
  token: string;
  admin: AdminPublic;
}
export interface UpdateElectionSettingsRequest {
  status: ElectionSettings;
  start_at: string | null;
  end_at: string | null;
  publish_results: boolean;
}


// ========= err
export interface ApiErrorBody {
  error: string;
}
