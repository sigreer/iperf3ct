-- Create users table
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY,
    username VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create hosts table
CREATE TABLE IF NOT EXISTS hosts (
    id UUID PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    hostname VARCHAR(255) NOT NULL,
    port INTEGER NOT NULL DEFAULT 22,
    username VARCHAR(255) NOT NULL,
    auth_type VARCHAR(50) NOT NULL,
    credentials_encrypted BYTEA NOT NULL,
    os_type VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create test_presets table
CREATE TABLE IF NOT EXISTS test_presets (
    id UUID PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    iperf_args JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create test_runs table
CREATE TABLE IF NOT EXISTS test_runs (
    id UUID PRIMARY KEY,
    client_host_id UUID NOT NULL REFERENCES hosts(id) ON DELETE CASCADE,
    server_host_id UUID NOT NULL REFERENCES hosts(id) ON DELETE CASCADE,
    preset_id UUID REFERENCES test_presets(id) ON DELETE SET NULL,
    custom_args JSONB,
    status VARCHAR(50) NOT NULL,
    error_message TEXT,
    started_at TIMESTAMPTZ,
    completed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create test_results table
CREATE TABLE IF NOT EXISTS test_results (
    id UUID PRIMARY KEY,
    test_run_id UUID UNIQUE NOT NULL REFERENCES test_runs(id) ON DELETE CASCADE,
    raw_json JSONB NOT NULL,
    summary JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create indexes
CREATE INDEX IF NOT EXISTS idx_test_runs_client_host ON test_runs(client_host_id);
CREATE INDEX IF NOT EXISTS idx_test_runs_server_host ON test_runs(server_host_id);
CREATE INDEX IF NOT EXISTS idx_test_runs_preset ON test_runs(preset_id);
CREATE INDEX IF NOT EXISTS idx_test_runs_status ON test_runs(status);
CREATE INDEX IF NOT EXISTS idx_test_runs_created_at ON test_runs(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_test_results_test_run ON test_results(test_run_id);
CREATE INDEX IF NOT EXISTS idx_test_results_created_at ON test_results(created_at DESC);
