import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { testsApi, resultsApi } from '../api/endpoints';
import type { CreateTestRequest } from '../types';

export function useTests() {
  return useQuery({
    queryKey: ['tests'],
    queryFn: testsApi.list,
    refetchInterval: 5000, // Poll for updates while tests are running
  });
}

export function useTest(id: string) {
  return useQuery({
    queryKey: ['tests', id],
    queryFn: () => testsApi.get(id),
    enabled: !!id,
    refetchInterval: (query) => {
      const status = query.state.data?.status;
      return status === 'running' || status === 'pending' ? 2000 : false;
    },
  });
}

export function useCreateTest() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (data: CreateTestRequest) => testsApi.create(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['tests'] });
    },
  });
}

export function useCancelTest() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => testsApi.cancel(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['tests'] });
    },
  });
}

export function useTestResults(testId: string) {
  return useQuery({
    queryKey: ['tests', testId, 'results'],
    queryFn: () => testsApi.getResults(testId),
    enabled: !!testId,
  });
}

export function useResults(params?: {
  host_id?: string;
  preset_id?: string;
  status?: string;
  limit?: number;
  offset?: number;
}) {
  return useQuery({
    queryKey: ['results', params],
    queryFn: () => resultsApi.query(params),
  });
}

export function useCompareResults(testIds: string[]) {
  return useQuery({
    queryKey: ['results', 'compare', testIds],
    queryFn: () => resultsApi.compare(testIds),
    enabled: testIds.length > 0,
  });
}
