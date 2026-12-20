# OSKADUSI ELECTION
On Develop

## Tech Stack
### Frontend
- Svelte Typescript
- Bun Package manager
- schadcn ui 
- Magic ui

### Backend
- Rust Axum

### Database
- SQLite

## Backend
Make sure you in the `backend` directory or run following command:
```bash
cd backend
```

Run Server
```bash
cargo run
```

Insert dummy data to database
```bash
cargo run -- --seed
```

Create admin
```bash
cargo run -- --create-admin <username> <password>
```