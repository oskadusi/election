# OSKADUSI ELECTION
e-voting for electing new leader in oskadusi organitation.

status: Work in-progress

## Project Structure
this repo is a monorpo project:

`./frontend`
for frontend development

`./backend`
for backend development


## Tech Stack
**Frontend**
- [Svelte](https://svelte.dev/) Typescript
- [Bun](https://bun.sh/) Package manager
- [schadcn ui](https://www.shadcn-svelte.com/)
- [Magic ui](https://animation-svelte.vercel.app/magic)

**Backend**
- Rust [Axum](https://docs.rs/axum/latest/axum/)

**Database**
- SQLite

## Prequelities
- Svelte 5
- Rust edition 2024
- Bun latest

## Quick Start (Local Development)
1. Clone our repo
```bash
git clone https://github.com/oskadusi/election
```
2. Setup `.env` (example in: `.env.example`)

3. Setup and run Backend server `http://localhost:3000`
```bash
cargo run -- --seed
cargo run -- --create-admin admin admin_password
cargo run
```
4. Setup and run Froned server `http://localhost:5173`
```bash
bun install
bun run dev
```

## Testing Account
**Note: the information provide below will be deleted when the app is ready for production**

**admin**
|username|password|
|:---:|:---:|
|whyfren|admin999|

**voter**
|nis|birthday|
|:---:|:---:|
|99999|2000-01-01|

## API Endpoints
|Endpoint|Method|
|:---:|:---:|
|"/health"|get(health_check)|
|"/api/candidates"|get(candidates_check)|
|"/api/settings"|get(election_settings_check)|
|"/api/results"|get(get_results)|
|"/api/auth/login"|post(voter_login)|
|"/api/voter/me"|get(voter_me)|
|"/api/vote"|post(submit_vote)|
|"/api/admin/login"|post(admin_login)|
|"/api/admin/me"|get(admin_me)|
|"/api/admin/election"|put(update_election)|

## Developing Rules
- Please keep the vote private **"not anyone know who votes who"**, even the database.
- Use `Authorization: Bearer` auth for `safari` compatible.
- Do not change the old sql file migration, if u want to migrate, add new file `0003_....sql`.
- Please use conventional commit massage e.g. `feat: ` `chore: ` `fix: `
- Please do pre commit check `cargo check` for backend, `bun check` for frontend.