import { Link } from 'react-router-dom';
import { useHosts } from '../hooks/useHosts';
import { useTests } from '../hooks/useTests';
import { usePresets } from '../hooks/usePresets';
import { Server, ListChecks, Activity, PlayCircle, CheckCircle, XCircle, Clock } from 'lucide-react';

export function Dashboard() {
  const { data: hosts } = useHosts();
  const { data: tests } = useTests();
  const { data: presets } = usePresets();

  const recentTests = tests?.slice(0, 5) || [];
  const runningTests = tests?.filter((t) => t.status === 'running') || [];
  const completedTests = tests?.filter((t) => t.status === 'completed') || [];
  const failedTests = tests?.filter((t) => t.status === 'failed') || [];

  const getStatusIcon = (status: string) => {
    switch (status) {
      case 'running':
        return <PlayCircle className="w-4 h-4 text-blue-500" />;
      case 'completed':
        return <CheckCircle className="w-4 h-4 text-green-500" />;
      case 'failed':
        return <XCircle className="w-4 h-4 text-red-500" />;
      default:
        return <Clock className="w-4 h-4 text-gray-500" />;
    }
  };

  return (
    <div className="space-y-8">
      <div>
        <h1 className="text-2xl font-bold text-gray-900">Dashboard</h1>
        <p className="text-gray-600">Overview of your network testing environment</p>
      </div>

      {/* Stats Cards */}
      <div className="grid grid-cols-1 md:grid-cols-4 gap-6">
        <div className="bg-white rounded-lg shadow p-6">
          <div className="flex items-center">
            <div className="p-3 bg-blue-100 rounded-lg">
              <Server className="w-6 h-6 text-blue-600" />
            </div>
            <div className="ml-4">
              <p className="text-sm font-medium text-gray-500">Hosts</p>
              <p className="text-2xl font-semibold text-gray-900">{hosts?.length || 0}</p>
            </div>
          </div>
        </div>

        <div className="bg-white rounded-lg shadow p-6">
          <div className="flex items-center">
            <div className="p-3 bg-green-100 rounded-lg">
              <ListChecks className="w-6 h-6 text-green-600" />
            </div>
            <div className="ml-4">
              <p className="text-sm font-medium text-gray-500">Presets</p>
              <p className="text-2xl font-semibold text-gray-900">{presets?.length || 0}</p>
            </div>
          </div>
        </div>

        <div className="bg-white rounded-lg shadow p-6">
          <div className="flex items-center">
            <div className="p-3 bg-purple-100 rounded-lg">
              <Activity className="w-6 h-6 text-purple-600" />
            </div>
            <div className="ml-4">
              <p className="text-sm font-medium text-gray-500">Running</p>
              <p className="text-2xl font-semibold text-gray-900">{runningTests.length}</p>
            </div>
          </div>
        </div>

        <div className="bg-white rounded-lg shadow p-6">
          <div className="flex items-center">
            <div className="p-3 bg-yellow-100 rounded-lg">
              <CheckCircle className="w-6 h-6 text-yellow-600" />
            </div>
            <div className="ml-4">
              <p className="text-sm font-medium text-gray-500">Completed</p>
              <p className="text-2xl font-semibold text-gray-900">{completedTests.length}</p>
            </div>
          </div>
        </div>
      </div>

      {/* Quick Actions */}
      <div className="bg-white rounded-lg shadow p-6">
        <h2 className="text-lg font-semibold text-gray-900 mb-4">Quick Actions</h2>
        <div className="flex flex-wrap gap-4">
          <Link
            to="/hosts"
            className="inline-flex items-center px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700 transition-colors"
          >
            <Server className="w-4 h-4 mr-2" />
            Add Host
          </Link>
          <Link
            to="/tests"
            className="inline-flex items-center px-4 py-2 bg-green-600 text-white rounded-md hover:bg-green-700 transition-colors"
          >
            <PlayCircle className="w-4 h-4 mr-2" />
            Run Test
          </Link>
          <Link
            to="/results"
            className="inline-flex items-center px-4 py-2 bg-purple-600 text-white rounded-md hover:bg-purple-700 transition-colors"
          >
            <Activity className="w-4 h-4 mr-2" />
            View Results
          </Link>
        </div>
      </div>

      {/* Recent Tests */}
      <div className="bg-white rounded-lg shadow">
        <div className="px-6 py-4 border-b border-gray-200">
          <h2 className="text-lg font-semibold text-gray-900">Recent Tests</h2>
        </div>
        {recentTests.length > 0 ? (
          <div className="divide-y divide-gray-200">
            {recentTests.map((test) => (
              <Link
                key={test.id}
                to={`/tests/${test.id}`}
                className="block px-6 py-4 hover:bg-gray-50 transition-colors"
              >
                <div className="flex items-center justify-between">
                  <div className="flex items-center space-x-3">
                    {getStatusIcon(test.status)}
                    <div>
                      <p className="text-sm font-medium text-gray-900">
                        Test {test.id.slice(0, 8)}
                      </p>
                      <p className="text-xs text-gray-500">
                        {new Date(test.created_at).toLocaleString()}
                      </p>
                    </div>
                  </div>
                  <span
                    className={`px-2 py-1 text-xs rounded-full ${
                      test.status === 'completed'
                        ? 'bg-green-100 text-green-800'
                        : test.status === 'running'
                        ? 'bg-blue-100 text-blue-800'
                        : test.status === 'failed'
                        ? 'bg-red-100 text-red-800'
                        : 'bg-gray-100 text-gray-800'
                    }`}
                  >
                    {test.status}
                  </span>
                </div>
              </Link>
            ))}
          </div>
        ) : (
          <div className="px-6 py-8 text-center text-gray-500">
            No tests yet. <Link to="/tests" className="text-blue-600 hover:underline">Run your first test</Link>
          </div>
        )}
      </div>

      {/* Failed Tests Alert */}
      {failedTests.length > 0 && (
        <div className="bg-red-50 border border-red-200 rounded-lg p-4">
          <div className="flex items-center">
            <XCircle className="w-5 h-5 text-red-500 mr-3" />
            <div>
              <h3 className="text-sm font-medium text-red-800">
                {failedTests.length} test{failedTests.length > 1 ? 's' : ''} failed
              </h3>
              <p className="text-sm text-red-600 mt-1">
                Check the test results for more details.
              </p>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
