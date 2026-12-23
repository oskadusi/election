const VOTER_KEY = 'voter_token';
const ADMIN_KEY = 'admin_token';

class AuthStore {
    voterToken = $state<string | null>(sessionStorage.getItem(VOTER_KEY));
    adminToken = $state<string | null>(sessionStorage.getItem(ADMIN_KEY));

    setVoterToken(token: string | null) {
        this.voterToken = token;
        if (token) {
            sessionStorage.setItem(VOTER_KEY, token)
        } else {
            sessionStorage.removeItem(VOTER_KEY)
        }
    }

    setAdminToken(token: string | null) {
        this.adminToken = token;
        if (token) {
            sessionStorage.setItem(ADMIN_KEY, token)
        } else {
            sessionStorage.removeItem(ADMIN_KEY)
        }
    }
}

export const auth = new AuthStore();