import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { presetsApi } from '../api/endpoints';
import type { CreatePresetRequest, UpdatePresetRequest } from '../types';

export function usePresets() {
  return useQuery({
    queryKey: ['presets'],
    queryFn: presetsApi.list,
  });
}

export function usePreset(id: string) {
  return useQuery({
    queryKey: ['presets', id],
    queryFn: () => presetsApi.get(id),
    enabled: !!id,
  });
}

export function useCreatePreset() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (data: CreatePresetRequest) => presetsApi.create(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['presets'] });
    },
  });
}

export function useUpdatePreset() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdatePresetRequest }) =>
      presetsApi.update(id, data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['presets'] });
    },
  });
}

export function useDeletePreset() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => presetsApi.delete(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['presets'] });
    },
  });
}
