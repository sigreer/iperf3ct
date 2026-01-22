import { useState } from 'react';
import { useHosts, useCreateHost, useDeleteHost, useTestConnection } from '../hooks/useHosts';
import type { CreateHostRequest, Host } from '../types';
import { Server, Plus, Trash2, Wifi, WifiOff, Loader2 } from 'lucide-react';

export function Hosts() {
  const { data: hosts, isLoading } = useHosts();
  const createHost = useCreateHost();
  const deleteHost = useDeleteHost();
  const testConnection = useTestConnection();

  const [showAddForm, setShowAddForm] = useState(false);
  const [formData, setFormData] = useState<CreateHostRequest>({
    name: '',
    hostname: '',
    port: 22,
    username: '',
    auth_type: 'password',
    credentials: '',
    os_type: 'linux',
  });
  const [testingHost, setTestingHost] = useState<string | null>(null);
  const [testResult, setTestResult] = useState<{id: string; success: boolean; message: string} | null>(null);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createHost.mutateAsync(formData);
      setShowAddForm(false);
      setFormData({
        name: '',
        hostname: '',
        port: 22,
        username: '',
        auth_type: 'password',
        credentials: '',
        os_type: 'linux',
      });
    } catch (error) {
      console.error('Failed to create host:', error);
    }
  };

  const handleTestConnection = async (host: Host) => {
    setTestingHost(host.id);
    setTestResult(null);
    try {
      const result = await testConnection.mutateAsync(host.id);
      setTestResult({ id: host.id, success: result.success, message: result.message });
    } catch (error) {
      setTestResult({ id: host.id, success: false, message: 'Connection test failed' });
    } finally {
      setTestingHost(null);
    }
  };

  const handleDelete = async (id: string) => {
    if (confirm('Are you sure you want to delete this host?')) {
      await deleteHost.mutateAsync(id);
    }
  };

  if (isLoading) {
    return <div className="text-center py-8 text-gray-500">Loading hosts...</div>;
  }

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">Hosts</h1>
          <p className="text-gray-600">Manage remote hosts for iperf3 testing</p>
        </div>
        <button
          onClick={() => setShowAddForm(true)}
          className="inline-flex items-center px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700 transition-colors"
        >
          <Plus className="w-4 h-4 mr-2" />
          Add Host
        </button>
      </div>

      {/* Add Host Form */}
      {showAddForm && (
        <div className="bg-white rounded-lg shadow p-6">
          <h2 className="text-lg font-semibold text-gray-900 mb-4">Add New Host</h2>
          <form onSubmit={handleSubmit} className="space-y-4">
            <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
              <div>
                <label className="block text-sm font-medium text-gray-700">Name</label>
                <input
                  type="text"
                  value={formData.name}
                  onChange={(e) => setFormData({ ...formData, name: e.target.value })}
                  required
                  className="mt-1 block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:ring-blue-500 focus:border-blue-500"
                  placeholder="Server 1"
                />
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700">Hostname/IP</label>
                <input
                  type="text"
                  value={formData.hostname}
                  onChange={(e) => setFormData({ ...formData, hostname: e.target.value })}
                  required
                  className="mt-1 block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:ring-blue-500 focus:border-blue-500"
                  placeholder="192.168.1.100"
                />
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700">SSH Port</label>
                <input
                  type="number"
                  value={formData.port}
                  onChange={(e) => setFormData({ ...formData, port: parseInt(e.target.value) })}
                  className="mt-1 block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:ring-blue-500 focus:border-blue-500"
                />
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700">Username</label>
                <input
                  type="text"
                  value={formData.username}
                  onChange={(e) => setFormData({ ...formData, username: e.target.value })}
                  required
                  className="mt-1 block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:ring-blue-500 focus:border-blue-500"
                  placeholder="root"
                />
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700">Auth Type</label>
                <select
                  value={formData.auth_type}
                  onChange={(e) => setFormData({ ...formData, auth_type: e.target.value as 'password' | 'key' })}
                  className="mt-1 block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:ring-blue-500 focus:border-blue-500"
                >
                  <option value="password">Password</option>
                  <option value="key">SSH Key</option>
                </select>
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700">OS Type</label>
                <select
                  value={formData.os_type}
                  onChange={(e) => setFormData({ ...formData, os_type: e.target.value as 'linux' | 'windows' })}
                  className="mt-1 block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:ring-blue-500 focus:border-blue-500"
                >
                  <option value="linux">Linux</option>
                  <option value="windows">Windows</option>
                </select>
              </div>
              <div className="md:col-span-2">
                <label className="block text-sm font-medium text-gray-700">
                  {formData.auth_type === 'password' ? 'Password' : 'Private Key'}
                </label>
                {formData.auth_type === 'password' ? (
                  <input
                    type="password"
                    value={formData.credentials}
                    onChange={(e) => setFormData({ ...formData, credentials: e.target.value })}
                    required
                    className="mt-1 block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:ring-blue-500 focus:border-blue-500"
                  />
                ) : (
                  <textarea
                    value={formData.credentials}
                    onChange={(e) => setFormData({ ...formData, credentials: e.target.value })}
                    required
                    rows={4}
                    className="mt-1 block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:ring-blue-500 focus:border-blue-500 font-mono text-sm"
                    placeholder="-----BEGIN OPENSSH PRIVATE KEY-----"
                  />
                )}
              </div>
            </div>
            <div className="flex justify-end space-x-3">
              <button
                type="button"
                onClick={() => setShowAddForm(false)}
                className="px-4 py-2 text-gray-700 bg-gray-100 rounded-md hover:bg-gray-200 transition-colors"
              >
                Cancel
              </button>
              <button
                type="submit"
                disabled={createHost.isPending}
                className="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700 transition-colors disabled:opacity-50"
              >
                {createHost.isPending ? 'Adding...' : 'Add Host'}
              </button>
            </div>
          </form>
        </div>
      )}

      {/* Hosts List */}
      <div className="bg-white rounded-lg shadow">
        {hosts && hosts.length > 0 ? (
          <div className="divide-y divide-gray-200">
            {hosts.map((host) => (
              <div key={host.id} className="p-6">
                <div className="flex items-center justify-between">
                  <div className="flex items-center space-x-4">
                    <div className="p-3 bg-gray-100 rounded-lg">
                      <Server className="w-6 h-6 text-gray-600" />
                    </div>
                    <div>
                      <h3 className="text-lg font-medium text-gray-900">{host.name}</h3>
                      <p className="text-sm text-gray-500">
                        {host.username}@{host.hostname}:{host.port}
                      </p>
                      <div className="flex items-center space-x-2 mt-1">
                        <span className="px-2 py-0.5 text-xs rounded bg-gray-100 text-gray-700">
                          {host.os_type}
                        </span>
                        <span className="px-2 py-0.5 text-xs rounded bg-gray-100 text-gray-700">
                          {host.auth_type}
                        </span>
                      </div>
                    </div>
                  </div>
                  <div className="flex items-center space-x-3">
                    {testResult?.id === host.id && (
                      <span className={`flex items-center text-sm ${testResult.success ? 'text-green-600' : 'text-red-600'}`}>
                        {testResult.success ? (
                          <Wifi className="w-4 h-4 mr-1" />
                        ) : (
                          <WifiOff className="w-4 h-4 mr-1" />
                        )}
                        {testResult.message}
                      </span>
                    )}
                    <button
                      onClick={() => handleTestConnection(host)}
                      disabled={testingHost === host.id}
                      className="inline-flex items-center px-3 py-1.5 text-sm border border-gray-300 rounded-md hover:bg-gray-50 transition-colors disabled:opacity-50"
                    >
                      {testingHost === host.id ? (
                        <Loader2 className="w-4 h-4 mr-1 animate-spin" />
                      ) : (
                        <Wifi className="w-4 h-4 mr-1" />
                      )}
                      Test
                    </button>
                    <button
                      onClick={() => handleDelete(host.id)}
                      className="inline-flex items-center px-3 py-1.5 text-sm text-red-600 border border-red-300 rounded-md hover:bg-red-50 transition-colors"
                    >
                      <Trash2 className="w-4 h-4 mr-1" />
                      Delete
                    </button>
                  </div>
                </div>
              </div>
            ))}
          </div>
        ) : (
          <div className="p-8 text-center text-gray-500">
            <Server className="w-12 h-12 mx-auto text-gray-300 mb-4" />
            <p>No hosts configured yet.</p>
            <button
              onClick={() => setShowAddForm(true)}
              className="mt-4 text-blue-600 hover:underline"
            >
              Add your first host
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
