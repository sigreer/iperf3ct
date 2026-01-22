# iperf3ct

A centralized web application for coordinating and automating iperf3 network performance testing across multiple hosts.

## Features

- **Host Management**: Add and manage remote hosts with SSH credentials
- **Test Execution**: Run iperf3 tests between host pairs
- **Preset Tests**: Pre-configured test profiles (TCP, UDP, bandwidth tests)
- **Results Storage**: PostgreSQL database for test results
- **Web Console**: React-based management interface
- **Results Visualization**: Charts and graphs of test results

## Prerequisites

- Rust (1.75+)
- Node.js (18+)
- PostgreSQL (14+)
- Docker & Docker Compose (optional, for database)

## Quick Start

### 1. Start the Database

```bash
docker compose up -d
```

### 2. Start the Backend

```bash
cd backend
cp .env .env.local  # Modify if needed
cargo run
```

The API server will start at http://localhost:3000

### 3. Start the Frontend

```bash
cd frontend
npm install
npm run dev
```

The web UI will be available at http://localhost:5173

### 4. Login

Default credentials:
- Username: `admin`
- Password: `admin`

## Project Structure

```
iperf3ct/
├── backend/              # Rust API server
│   ├── src/
│   │   ├── api/          # HTTP handlers and routes
│   │   ├── db/           # Database entities and migrations
│   │   ├── ssh/          # SSH client implementation
│   │   └── iperf/        # iperf3 test coordination
│   └── migrations/       # SQL migrations
├── frontend/             # React web application
│   └── src/
│       ├── api/          # API client
│       ├── components/   # React components
│       ├── pages/        # Page components
│       └── hooks/        # Custom React hooks
└── docker-compose.yml    # PostgreSQL setup
```

## Configuration

### Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `DATABASE_URL` | PostgreSQL connection string | Required |
| `JWT_SECRET` | Secret for JWT token signing | Required |
| `ENCRYPTION_KEY` | 32-byte base64 key for credential encryption | Required |
| `SERVER_HOST` | API server bind address | `0.0.0.0` |
| `SERVER_PORT` | API server port | `3000` |
| `RUST_LOG` | Log level | `info` |

### Generating Secrets

```bash
# Generate JWT secret
openssl rand -base64 32

# Generate encryption key
openssl rand -base64 32
```

## API Endpoints

### Authentication
- `POST /api/auth/login` - Login
- `POST /api/auth/logout` - Logout
- `GET /api/auth/me` - Current user info

### Hosts
- `GET /api/hosts` - List hosts
- `POST /api/hosts` - Create host
- `GET /api/hosts/:id` - Get host
- `PUT /api/hosts/:id` - Update host
- `DELETE /api/hosts/:id` - Delete host
- `POST /api/hosts/:id/test` - Test SSH connection

### Test Presets
- `GET /api/presets` - List presets
- `POST /api/presets` - Create preset
- `GET /api/presets/:id` - Get preset
- `PUT /api/presets/:id` - Update preset
- `DELETE /api/presets/:id` - Delete preset

### Tests
- `GET /api/tests` - List test runs
- `POST /api/tests` - Start new test
- `GET /api/tests/:id` - Get test run
- `DELETE /api/tests/:id` - Cancel test
- `GET /api/tests/:id/results` - Get test results

### Results
- `GET /api/results` - Query results with filters
- `GET /api/results/compare` - Compare multiple results

## Development

### Backend

```bash
cd backend

# Check code
cargo check

# Run tests
cargo test

# Run with debug logging
RUST_LOG=debug cargo run
```

### Frontend

```bash
cd frontend

# Install dependencies
npm install

# Development server
npm run dev

# Type checking
npm run type-check

# Linting
npm run lint

# Production build
npm run build
```

## License

MIT
