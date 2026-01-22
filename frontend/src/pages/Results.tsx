import { useState } from 'react';
import { useSearchParams } from 'react-router-dom';
import { useResults, useTestResults } from '../hooks/useTests';
import { useHosts } from '../hooks/useHosts';
import { usePresets } from '../hooks/usePresets';
import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip, Legend, ResponsiveContainer } from 'recharts';
import { BarChart3, ArrowUpRight, ArrowDownRight, Cpu, RefreshCw } from 'lucide-react';

function formatBits(bits: number): string {
  if (bits >= 1e9) return `${(bits / 1e9).toFixed(2)} Gbps`;
  if (bits >= 1e6) return `${(bits / 1e6).toFixed(2)} Mbps`;
  if (bits >= 1e3) return `${(bits / 1e3).toFixed(2)} Kbps`;
  return `${bits.toFixed(2)} bps`;
}

function formatBytes(bytes: number): string {
  if (bytes >= 1e9) return `${(bytes / 1e9).toFixed(2)} GB`;
  if (bytes >= 1e6) return `${(bytes / 1e6).toFixed(2)} MB`;
  if (bytes >= 1e3) return `${(bytes / 1e3).toFixed(2)} KB`;
  return `${bytes} B`;
}

export function Results() {
  const [searchParams] = useSearchParams();
  const testIdParam = searchParams.get('test_id');

  const { data: hosts } = useHosts();
  const { data: presets } = usePresets();
  const { data: results, isLoading } = useResults({ limit: 20 });
  const { data: selectedResult } = useTestResults(testIdParam || '');

  const [selectedTestId, setSelectedTestId] = useState<string | null>(testIdParam);

  const getHostName = (id: string) => {
    const host = hosts?.find((h) => h.id === id);
    return host?.name || id.slice(0, 8);
  };

  const getPresetName = (id: string | undefined) => {
    if (!id) return 'Custom';
    const preset = presets?.find((p) => p.id === id);
    return preset?.name || 'Unknown';
  };

  const activeResult = selectedTestId
    ? (selectedResult || results?.find((r) => r.test.id === selectedTestId)?.result)
    : null;

  // Prepare chart data from intervals
  const chartData = activeResult?.raw_json?.intervals?.map((interval) => ({
    time: interval.sum.end,
    bandwidth: interval.sum.bits_per_second / 1e9, // Convert to Gbps
    retransmits: interval.sum.retransmits || 0,
  })) || [];

  if (isLoading) {
    return <div className="text-center py-8 text-gray-500">Loading results...</div>;
  }

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-gray-900">Results</h1>
        <p className="text-gray-600">View and analyze iperf3 test results</p>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        {/* Results List */}
        <div className="lg:col-span-1">
          <div className="bg-white rounded-lg shadow">
            <div className="px-4 py-3 border-b border-gray-200">
              <h2 className="font-semibold text-gray-900">Test Results</h2>
            </div>
            {results && results.length > 0 ? (
              <div className="divide-y divide-gray-100 max-h-[600px] overflow-y-auto">
                {results.map(({ result, test }) => (
                  <button
                    key={result.id}
                    onClick={() => setSelectedTestId(test.id)}
                    className={`w-full px-4 py-3 text-left hover:bg-gray-50 transition-colors ${
                      selectedTestId === test.id ? 'bg-blue-50 border-l-4 border-blue-500' : ''
                    }`}
                  >
                    <div className="flex items-center justify-between">
                      <div>
                        <p className="text-sm font-medium text-gray-900">
                          {getHostName(test.client_host_id)} → {getHostName(test.server_host_id)}
                        </p>
                        <p className="text-xs text-gray-500">
                          {getPresetName(test.preset_id)} · {new Date(result.created_at).toLocaleString()}
                        </p>
                      </div>
                      <div className="text-right">
                        <p className="text-sm font-semibold text-green-600">
                          {formatBits(result.summary.bits_per_second_sent)}
                        </p>
                      </div>
                    </div>
                  </button>
                ))}
              </div>
            ) : (
              <div className="p-8 text-center text-gray-500">
                <BarChart3 className="w-12 h-12 mx-auto text-gray-300 mb-4" />
                <p>No results yet.</p>
              </div>
            )}
          </div>
        </div>

        {/* Result Details */}
        <div className="lg:col-span-2">
          {activeResult ? (
            <div className="space-y-6">
              {/* Summary Cards */}
              <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
                <div className="bg-white rounded-lg shadow p-4">
                  <div className="flex items-center justify-between">
                    <span className="text-sm text-gray-500">Sent</span>
                    <ArrowUpRight className="w-4 h-4 text-green-500" />
                  </div>
                  <p className="text-xl font-bold text-gray-900 mt-1">
                    {formatBits(activeResult.summary.bits_per_second_sent)}
                  </p>
                  <p className="text-xs text-gray-500">
                    {formatBytes(activeResult.summary.bytes_sent)}
                  </p>
                </div>
                <div className="bg-white rounded-lg shadow p-4">
                  <div className="flex items-center justify-between">
                    <span className="text-sm text-gray-500">Received</span>
                    <ArrowDownRight className="w-4 h-4 text-blue-500" />
                  </div>
                  <p className="text-xl font-bold text-gray-900 mt-1">
                    {formatBits(activeResult.summary.bits_per_second_received)}
                  </p>
                  <p className="text-xs text-gray-500">
                    {formatBytes(activeResult.summary.bytes_received)}
                  </p>
                </div>
                <div className="bg-white rounded-lg shadow p-4">
                  <div className="flex items-center justify-between">
                    <span className="text-sm text-gray-500">Retransmits</span>
                    <RefreshCw className="w-4 h-4 text-yellow-500" />
                  </div>
                  <p className="text-xl font-bold text-gray-900 mt-1">
                    {activeResult.summary.retransmits ?? 'N/A'}
                  </p>
                  <p className="text-xs text-gray-500">
                    {activeResult.summary.protocol.toUpperCase()}
                  </p>
                </div>
                <div className="bg-white rounded-lg shadow p-4">
                  <div className="flex items-center justify-between">
                    <span className="text-sm text-gray-500">CPU Usage</span>
                    <Cpu className="w-4 h-4 text-purple-500" />
                  </div>
                  <p className="text-xl font-bold text-gray-900 mt-1">
                    {activeResult.summary.cpu_host.toFixed(1)}%
                  </p>
                  <p className="text-xs text-gray-500">
                    Remote: {activeResult.summary.cpu_remote.toFixed(1)}%
                  </p>
                </div>
              </div>

              {/* Bandwidth Chart */}
              {chartData.length > 0 && (
                <div className="bg-white rounded-lg shadow p-6">
                  <h3 className="font-semibold text-gray-900 mb-4">Bandwidth Over Time</h3>
                  <div className="h-64">
                    <ResponsiveContainer width="100%" height="100%">
                      <LineChart data={chartData}>
                        <CartesianGrid strokeDasharray="3 3" />
                        <XAxis
                          dataKey="time"
                          tickFormatter={(v) => `${v.toFixed(0)}s`}
                          label={{ value: 'Time (s)', position: 'bottom', offset: -5 }}
                        />
                        <YAxis
                          tickFormatter={(v) => `${v.toFixed(1)}`}
                          label={{ value: 'Gbps', angle: -90, position: 'insideLeft' }}
                        />
                        <Tooltip
                          formatter={(value: number) => [`${value.toFixed(2)} Gbps`, 'Bandwidth']}
                          labelFormatter={(label) => `Time: ${label}s`}
                        />
                        <Legend />
                        <Line
                          type="monotone"
                          dataKey="bandwidth"
                          stroke="#3b82f6"
                          strokeWidth={2}
                          dot={false}
                          name="Bandwidth"
                        />
                      </LineChart>
                    </ResponsiveContainer>
                  </div>
                </div>
              )}

              {/* Raw Details */}
              <div className="bg-white rounded-lg shadow p-6">
                <h3 className="font-semibold text-gray-900 mb-4">Test Details</h3>
                <dl className="grid grid-cols-2 gap-4 text-sm">
                  <div>
                    <dt className="text-gray-500">Protocol</dt>
                    <dd className="font-medium text-gray-900">
                      {activeResult.summary.protocol.toUpperCase()}
                    </dd>
                  </div>
                  <div>
                    <dt className="text-gray-500">Duration</dt>
                    <dd className="font-medium text-gray-900">
                      {activeResult.summary.duration_seconds.toFixed(1)}s
                    </dd>
                  </div>
                  <div>
                    <dt className="text-gray-500">iperf3 Version</dt>
                    <dd className="font-medium text-gray-900">
                      {activeResult.raw_json?.start?.version || 'Unknown'}
                    </dd>
                  </div>
                  <div>
                    <dt className="text-gray-500">Streams</dt>
                    <dd className="font-medium text-gray-900">
                      {activeResult.raw_json?.start?.test_start?.num_streams || 1}
                    </dd>
                  </div>
                </dl>
              </div>
            </div>
          ) : (
            <div className="bg-white rounded-lg shadow p-8 text-center text-gray-500">
              <BarChart3 className="w-16 h-16 mx-auto text-gray-300 mb-4" />
              <p>Select a test result to view details</p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
