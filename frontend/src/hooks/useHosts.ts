import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { hostsApi } from '../api/endpoints';
import type { CreateHostRequest, UpdateHostRequest } from '../types';

export function useHosts() {
  return useQuery({
    queryKey: ['hosts'],
    queryFn: hostsApi.list,
  });
}

export function useHost(id: string) {
  return useQuery({
    queryKey: ['hosts', id],
    queryFn: () => hostsApi.get(id),
    enabled: !!id,
  });
}

export function useCreateHost() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (data: CreateHostRequest) => hostsApi.create(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['hosts'] });
    },
  });
}

export function useUpdateHost() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateHostRequest }) =>
      hostsApi.update(id, data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['hosts'] });
    },
  });
}

export function useDeleteHost() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => hostsApi.delete(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['hosts'] });
    },
  });
}

export function useTestConnection() {
  return useMutation({
    mutationFn: (id: string) => hostsApi.testConnection(id),
  });
}
