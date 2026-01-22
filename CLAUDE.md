# iperf3ct

A centralized web application for coordinating and automating iperf3 network performance testing across multiple hosts.

## Project Structure

```
iperf3ct/
├── backend/          # Rust API server (Axum + SeaORM + russh)
├── frontend/         # React + TypeScript + Tailwind + Vite
├── docs/             # Documentation (future)
└── docker-compose.yml
```

## Tech Stack

**Backend (Rust)**
- Axum 0.8 - Web framework
- SeaORM 1.1 - PostgreSQL ORM
- russh 0.50 - SSH client for remote host execution
- JWT auth with argon2 password hashing
- AES-GCM encryption for stored credentials

**Frontend (React)**
- React 18 + TypeScript
- Vite 5 for dev/build
- Tailwind CSS for styling
- TanStack Query for data fetching
- Recharts for visualization
- React Router for navigation

## Development Commands

```bash
# Start PostgreSQL
docker compose up -d

# Backend
cd backend && cargo run

# Frontend
cd frontend && npm run dev
```

## Key Files

- `backend/src/main.rs` - Server entry point
- `backend/src/api/routes.rs` - All API route definitions
- `backend/src/ssh/client.rs` - SSH connection handling
- `backend/src/iperf/coordinator.rs` - Test execution logic
- `frontend/src/App.tsx` - React app entry with routing
- `frontend/src/hooks/` - React Query hooks for API calls

## API Endpoints

- `POST /api/auth/login` - Login
- `GET /api/hosts` - List hosts
- `POST /api/hosts` - Create host
- `POST /api/hosts/:id/test` - Test SSH connection
- `GET /api/presets` - List test presets
- `POST /api/tests` - Start a new iperf3 test
- `GET /api/results` - Query test results

## Default Credentials

- Username: `admin`
- Password: `admin`

## Environment Variables

Required in `backend/.env`:
- `DATABASE_URL` - PostgreSQL connection string
- `JWT_SECRET` - Secret for JWT signing
- `ENCRYPTION_KEY` - 32-byte base64 key for credential encryption
