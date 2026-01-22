import api from './client';
import type {
  LoginRequest,
  LoginResponse,
  User,
  Host,
  CreateHostRequest,
  UpdateHostRequest,
  TestConnectionResponse,
  TestPreset,
  CreatePresetRequest,
  UpdatePresetRequest,
  TestRun,
  CreateTestRequest,
  TestResult,
  ResultWithTest,
  CompareResult,
} from '../types';

// Auth
export const authApi = {
  login: (data: LoginRequest) =>
    api.post<LoginResponse>('/auth/login', data).then((r) => r.data),
  logout: () => api.post('/auth/logout').then((r) => r.data),
  me: () => api.get<User>('/auth/me').then((r) => r.data),
};

// Hosts
export const hostsApi = {
  list: () => api.get<Host[]>('/hosts').then((r) => r.data),
  get: (id: string) => api.get<Host>(`/hosts/${id}`).then((r) => r.data),
  create: (data: CreateHostRequest) =>
    api.post<Host>('/hosts', data).then((r) => r.data),
  update: (id: string, data: UpdateHostRequest) =>
    api.put<Host>(`/hosts/${id}`, data).then((r) => r.data),
  delete: (id: string) => api.delete(`/hosts/${id}`).then((r) => r.data),
  testConnection: (id: string) =>
    api.post<TestConnectionResponse>(`/hosts/${id}/test`).then((r) => r.data),
};

// Presets
export const presetsApi = {
  list: () => api.get<TestPreset[]>('/presets').then((r) => r.data),
  get: (id: string) => api.get<TestPreset>(`/presets/${id}`).then((r) => r.data),
  create: (data: CreatePresetRequest) =>
    api.post<TestPreset>('/presets', data).then((r) => r.data),
  update: (id: string, data: UpdatePresetRequest) =>
    api.put<TestPreset>(`/presets/${id}`, data).then((r) => r.data),
  delete: (id: string) => api.delete(`/presets/${id}`).then((r) => r.data),
};

// Tests
export const testsApi = {
  list: () => api.get<TestRun[]>('/tests').then((r) => r.data),
  get: (id: string) => api.get<TestRun>(`/tests/${id}`).then((r) => r.data),
  create: (data: CreateTestRequest) =>
    api.post<TestRun>('/tests', data).then((r) => r.data),
  cancel: (id: string) => api.delete(`/tests/${id}`).then((r) => r.data),
  getResults: (id: string) =>
    api.get<TestResult>(`/tests/${id}/results`).then((r) => r.data),
};

// Results
export const resultsApi = {
  query: (params?: {
    host_id?: string;
    preset_id?: string;
    status?: string;
    from?: string;
    to?: string;
    limit?: number;
    offset?: number;
  }) => api.get<ResultWithTest[]>('/results', { params }).then((r) => r.data),
  compare: (testIds: string[]) =>
    api
      .get<CompareResult>('/results/compare', {
        params: { test_ids: testIds.join(',') },
      })
      .then((r) => r.data),
};
