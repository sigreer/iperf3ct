import { useState } from 'react';
import { Link } from 'react-router-dom';
import { useHosts } from '../hooks/useHosts';
import { usePresets } from '../hooks/usePresets';
import { useTests, useCreateTest, useCancelTest } from '../hooks/useTests';
import type { CreateTestRequest } from '../types';
import { PlayCircle, StopCircle, CheckCircle, XCircle, Clock, Loader2 } from 'lucide-react';

export function Tests() {
  const { data: hosts } = useHosts();
  const { data: presets } = usePresets();
  const { data: tests, isLoading } = useTests();
  const createTest = useCreateTest();
  const cancelTest = useCancelTest();

  const [showNewTest, setShowNewTest] = useState(false);
  const [formData, setFormData] = useState<CreateTestRequest>({
    client_host_id: '',
    server_host_id: '',
    preset_id: '',
  });

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const data: CreateTestRequest = {
        client_host_id: formData.client_host_id,
        server_host_id: formData.server_host_id,
      };
      if (formData.preset_id) {
        data.preset_id = formData.preset_id;
      }
      await createTest.mutateAsync(data);
      setShowNewTest(false);
      setFormData({ client_host_id: '', server_host_id: '', preset_id: '' });
    } catch (error) {
      console.error('Failed to create test:', error);
    }
  };

  const handleCancel = async (id: string) => {
    if (confirm('Are you sure you want to cancel this test?')) {
      await cancelTest.mutateAsync(id);
    }
  };

  const getStatusIcon = (status: string) => {
    switch (status) {
      case 'running':
        return <Loader2 className="w-5 h-5 text-blue-500 animate-spin" />;
      case 'completed':
        return <CheckCircle className="w-5 h-5 text-green-500" />;
      case 'failed':
        return <XCircle className="w-5 h-5 text-red-500" />;
      case 'cancelled':
        return <StopCircle className="w-5 h-5 text-gray-500" />;
      default:
        return <Clock className="w-5 h-5 text-yellow-500" />;
    }
  };

  const getStatusBadgeClass = (status: string) => {
    switch (status) {
      case 'running':
        return 'bg-blue-100 text-blue-800';
      case 'completed':
        return 'bg-green-100 text-green-800';
      case 'failed':
        return 'bg-red-100 text-red-800';
      case 'cancelled':
        return 'bg-gray-100 text-gray-800';
      default:
        return 'bg-yellow-100 text-yellow-800';
    }
  };

  const getHostName = (id: string) => {
    const host = hosts?.find((h) => h.id === id);
    return host?.name || id.slice(0, 8);
  };

  const getPresetName = (id: string | undefined) => {
    if (!id) return 'Custom';
    const preset = presets?.find((p) => p.id === id);
    return preset?.name || 'Unknown';
  };

  if (isLoading) {
    return <div className="text-center py-8 text-gray-500">Loading tests...</div>;
  }

  const hasRunningTest = tests?.some((t) => t.status === 'running' || t.status === 'pending');

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">Tests</h1>
          <p className="text-gray-600">Run and manage iperf3 performance tests</p>
        </div>
        <button
          onClick={() => setShowNewTest(true)}
          disabled={hasRunningTest || !hosts?.length}
          className="inline-flex items-center px-4 py-2 bg-green-600 text-white rounded-md hover:bg-green-700 transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
        >
          <PlayCircle className="w-4 h-4 mr-2" />
          New Test
        </button>
      </div>

      {hasRunningTest && (
        <div className="bg-blue-50 border border-blue-200 rounded-lg p-4">
          <p className="text-blue-800 text-sm">
            A test is currently running. Only one test can run at a time.
          </p>
        </div>
      )}

      {!hosts?.length && (
        <div className="bg-yellow-50 border border-yellow-200 rounded-lg p-4">
          <p className="text-yellow-800 text-sm">
            No hosts configured. <Link to="/hosts" className="underline">Add a host</Link> to start testing.
          </p>
        </div>
      )}

      {/* New Test Form */}
      {showNewTest && (
        <div className="bg-white rounded-lg shadow p-6">
          <h2 className="text-lg font-semibold text-gray-900 mb-4">New Test</h2>
          <form onSubmit={handleSubmit} className="space-y-4">
            <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
              <div>
                <label className="block text-sm font-medium text-gray-700">Client Host</label>
                <select
                  value={formData.client_host_id}
                  onChange={(e) => setFormData({ ...formData, client_host_id: e.target.value })}
                  required
                  className="mt-1 block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:ring-blue-500 focus:border-blue-500"
                >
                  <option value="">Select client...</option>
                  {hosts?.map((host) => (
                    <option key={host.id} value={host.id}>
                      {host.name} ({host.hostname})
                    </option>
                  ))}
                </select>
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700">Server Host</label>
                <select
                  value={formData.server_host_id}
                  onChange={(e) => setFormData({ ...formData, server_host_id: e.target.value })}
                  required
                  className="mt-1 block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:ring-blue-500 focus:border-blue-500"
                >
                  <option value="">Select server...</option>
                  {hosts?.map((host) => (
                    <option key={host.id} value={host.id}>
                      {host.name} ({host.hostname})
                    </option>
                  ))}
                </select>
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700">Test Preset</label>
                <select
                  value={formData.preset_id}
                  onChange={(e) => setFormData({ ...formData, preset_id: e.target.value })}
                  className="mt-1 block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:ring-blue-500 focus:border-blue-500"
                >
                  <option value="">Default (TCP 10s)</option>
                  {presets?.map((preset) => (
                    <option key={preset.id} value={preset.id}>
                      {preset.name}
                    </option>
                  ))}
                </select>
              </div>
            </div>
            <div className="flex justify-end space-x-3">
              <button
                type="button"
                onClick={() => setShowNewTest(false)}
                className="px-4 py-2 text-gray-700 bg-gray-100 rounded-md hover:bg-gray-200 transition-colors"
              >
                Cancel
              </button>
              <button
                type="submit"
                disabled={createTest.isPending}
                className="px-4 py-2 bg-green-600 text-white rounded-md hover:bg-green-700 transition-colors disabled:opacity-50"
              >
                {createTest.isPending ? 'Starting...' : 'Start Test'}
              </button>
            </div>
          </form>
        </div>
      )}

      {/* Tests List */}
      <div className="bg-white rounded-lg shadow">
        {tests && tests.length > 0 ? (
          <div className="divide-y divide-gray-200">
            {tests.map((test) => (
              <div key={test.id} className="p-6">
                <div className="flex items-center justify-between">
                  <div className="flex items-center space-x-4">
                    {getStatusIcon(test.status)}
                    <div>
                      <div className="flex items-center space-x-2">
                        <span className="font-medium text-gray-900">
                          {getHostName(test.client_host_id)}
                        </span>
                        <span className="text-gray-400">→</span>
                        <span className="font-medium text-gray-900">
                          {getHostName(test.server_host_id)}
                        </span>
                      </div>
                      <div className="flex items-center space-x-2 mt-1 text-sm text-gray-500">
                        <span>{getPresetName(test.preset_id)}</span>
                        <span>·</span>
                        <span>{new Date(test.created_at).toLocaleString()}</span>
                      </div>
                    </div>
                  </div>
                  <div className="flex items-center space-x-3">
                    <span className={`px-2 py-1 text-xs rounded-full ${getStatusBadgeClass(test.status)}`}>
                      {test.status}
                    </span>
                    {(test.status === 'running' || test.status === 'pending') && (
                      <button
                        onClick={() => handleCancel(test.id)}
                        className="inline-flex items-center px-3 py-1.5 text-sm text-red-600 border border-red-300 rounded-md hover:bg-red-50 transition-colors"
                      >
                        <StopCircle className="w-4 h-4 mr-1" />
                        Cancel
                      </button>
                    )}
                    {test.status === 'completed' && (
                      <Link
                        to={`/results?test_id=${test.id}`}
                        className="inline-flex items-center px-3 py-1.5 text-sm text-blue-600 border border-blue-300 rounded-md hover:bg-blue-50 transition-colors"
                      >
                        View Results
                      </Link>
                    )}
                  </div>
                </div>
              </div>
            ))}
          </div>
        ) : (
          <div className="p-8 text-center text-gray-500">
            <PlayCircle className="w-12 h-12 mx-auto text-gray-300 mb-4" />
            <p>No tests yet.</p>
            <button
              onClick={() => setShowNewTest(true)}
              disabled={!hosts?.length}
              className="mt-4 text-blue-600 hover:underline disabled:text-gray-400 disabled:no-underline"
            >
              Run your first test
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
