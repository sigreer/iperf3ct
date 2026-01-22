export interface User {
  id: string;
  username: string;
}

export interface LoginRequest {
  username: string;
  password: string;
}

export interface LoginResponse {
  token: string;
  user: User;
}

export interface Host {
  id: string;
  name: string;
  hostname: string;
  port: number;
  username: string;
  auth_type: 'password' | 'key';
  os_type: 'linux' | 'windows';
  created_at: string;
  updated_at: string;
}

export interface CreateHostRequest {
  name: string;
  hostname: string;
  port?: number;
  username: string;
  auth_type: 'password' | 'key';
  credentials: string;
  os_type: 'linux' | 'windows';
}

export interface UpdateHostRequest {
  name?: string;
  hostname?: string;
  port?: number;
  username?: string;
  auth_type?: 'password' | 'key';
  credentials?: string;
  os_type?: 'linux' | 'windows';
}

export interface TestConnectionResponse {
  success: boolean;
  message: string;
  latency_ms?: number;
}

export interface TestPreset {
  id: string;
  name: string;
  description?: string;
  iperf_args: Record<string, unknown>;
  created_at: string;
}

export interface CreatePresetRequest {
  name: string;
  description?: string;
  iperf_args: Record<string, unknown>;
}

export interface UpdatePresetRequest {
  name?: string;
  description?: string;
  iperf_args?: Record<string, unknown>;
}

export type TestStatus = 'pending' | 'running' | 'completed' | 'failed' | 'cancelled';

export interface TestRun {
  id: string;
  client_host_id: string;
  server_host_id: string;
  preset_id?: string;
  custom_args?: Record<string, unknown>;
  status: TestStatus;
  started_at?: string;
  completed_at?: string;
  created_at: string;
}

export interface CreateTestRequest {
  client_host_id: string;
  server_host_id: string;
  preset_id?: string;
  custom_args?: Record<string, unknown>;
}

export interface TestResult {
  id: string;
  test_run_id: string;
  raw_json: Iperf3Result;
  summary: TestSummary;
  created_at: string;
}

export interface TestSummary {
  protocol: string;
  duration_seconds: number;
  bytes_sent: number;
  bytes_received: number;
  bits_per_second_sent: number;
  bits_per_second_received: number;
  retransmits?: number;
  cpu_host: number;
  cpu_remote: number;
}

export interface Iperf3Result {
  start: {
    connected: Array<{
      socket: number;
      local_host: string;
      local_port: number;
      remote_host: string;
      remote_port: number;
    }>;
    version: string;
    system_info: string;
    timestamp: {
      time: string;
      timesecs: number;
    };
    test_start: {
      protocol: string;
      num_streams: number;
      blksize: number;
      duration: number;
    };
  };
  intervals: Array<{
    streams: Array<{
      socket: number;
      start: number;
      end: number;
      seconds: number;
      bytes: number;
      bits_per_second: number;
      retransmits?: number;
    }>;
    sum: {
      start: number;
      end: number;
      seconds: number;
      bytes: number;
      bits_per_second: number;
      retransmits?: number;
    };
  }>;
  end: {
    sum_sent: {
      start: number;
      end: number;
      seconds: number;
      bytes: number;
      bits_per_second: number;
      retransmits?: number;
    };
    sum_received: {
      start: number;
      end: number;
      seconds: number;
      bytes: number;
      bits_per_second: number;
    };
    cpu_utilization_percent: {
      host_total: number;
      host_user: number;
      host_system: number;
      remote_total: number;
      remote_user: number;
      remote_system: number;
    };
  };
}

export interface ResultWithTest {
  result: TestResult;
  test: TestRun;
}

export interface CompareResult {
  tests: Array<{
    test_id: string;
    client_host_id: string;
    server_host_id: string;
    preset_id?: string;
    created_at: string;
    summary: TestSummary;
  }>;
}

export interface ApiError {
  error: string;
  status: number;
}
