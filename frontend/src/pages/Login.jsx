import { useState } from 'react';
import { Link } from 'react-router-dom';
import { Eye, EyeOff, Radio } from 'lucide-react';
import useAuth from '../hooks/useAuth';

const Login = () => {
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [showPassword, setShowPassword] = useState(false);
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);
  const { loginUser } = useAuth();

  const handleLogin = async () => {
    if (!email || !password) {
      setError('Please enter both your email address and password.');
      return;
    }
    setError('');
    setLoading(true);
    const result = await loginUser(email, password);
    if (!result.success) {
      setError(result.error || 'Invalid email or password. Please try again.');
    }
    setLoading(false);
  };

  const handleKeyDown = (e) => {
    if (e.key === 'Enter') handleLogin();
  };

  return (
    <div className="min-h-screen bg-canvas text-ink-primary grid lg:grid-cols-2">
      {/* Editorial Identity Pane (Desktop) */}
      <div className="hidden lg:flex flex-col justify-between bg-sidebar border-r border-border-subtle p-12">
        <div className="flex items-center gap-2.5">
          <div className="h-8 w-8 rounded-md bg-accent-faint border border-accent-border text-accent flex items-center justify-center">
            <Radio size={16} />
          </div>
          <span className="text-base font-semibold tracking-tight text-ink-primary">Nexus</span>
        </div>

        <div className="max-w-md space-y-6">
          <h2 className="text-3xl font-bold tracking-tight text-ink-primary leading-tight">
            Team communication, stripped of noise.
          </h2>
          <p className="text-sm text-ink-muted leading-relaxed">
            Focused channels, single-level threads, direct messages, and built-in voice dictation in a fast self-hosted workspace.
          </p>
          <div className="pt-4 border-t border-border-subtle grid grid-cols-3 gap-4 text-xs">
            <div>
              <p className="font-semibold text-ink-primary">Channels</p>
              <p className="text-ink-faint mt-0.5">Real-time streams</p>
            </div>
            <div>
              <p className="font-semibold text-ink-primary">Threads</p>
              <p className="text-ink-faint mt-0.5">Contextual replies</p>
            </div>
            <div>
              <p className="font-semibold text-ink-primary">Voice</p>
              <p className="text-ink-faint mt-0.5">Hands-free actions</p>
            </div>
          </div>
        </div>

        <p className="text-xs font-mono text-ink-faint">
          Nexus Workspace
        </p>
      </div>

      {/* Sign-in Form Pane */}
      <div className="flex items-center justify-center p-6 sm:p-10">
        <div className="w-full max-w-sm bg-surface border border-border-strong rounded-xl p-7 sm:p-8">
          <div className="flex flex-col items-start mb-7">
            <div className="lg:hidden flex items-center gap-2 mb-5">
              <div className="h-8 w-8 rounded-md bg-accent-faint border border-accent-border text-accent flex items-center justify-center">
                <Radio size={16} />
              </div>
              <span className="text-base font-semibold tracking-tight text-ink-primary">Nexus</span>
            </div>
            <h1 className="text-xl font-bold text-ink-primary tracking-tight">Sign in</h1>
            <p className="text-xs text-ink-muted mt-1">
              Enter your credentials to open your workspace.
            </p>
          </div>

          {error && (
            <div
              role="alert"
              className="mb-4 p-2.5 rounded-md bg-danger/10 border border-danger/30 text-xs text-danger font-medium"
            >
              {error}
            </div>
          )}

          <div className="space-y-4">
            <div>
              <label
                htmlFor="login-email"
                className="block text-xs font-medium text-ink-secondary mb-1.5"
              >
                Email address
              </label>
              <input
                id="login-email"
                type="email"
                placeholder="you@domain.com"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                onKeyDown={handleKeyDown}
                className="w-full bg-input border border-border-strong rounded-lg px-3 py-2 text-sm text-ink-primary placeholder:text-ink-faint focus:outline-none focus:border-accent focus:ring-1 focus:ring-accent transition-colors"
              />
            </div>

            <div>
              <label
                htmlFor="login-password"
                className="block text-xs font-medium text-ink-secondary mb-1.5"
              >
                Password
              </label>
              <div className="relative">
                <input
                  id="login-password"
                  type={showPassword ? 'text' : 'password'}
                  placeholder="Enter password"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  onKeyDown={handleKeyDown}
                  className="w-full bg-input border border-border-strong rounded-lg px-3 py-2 pr-9 text-sm text-ink-primary placeholder:text-ink-faint focus:outline-none focus:border-accent focus:ring-1 focus:ring-accent transition-colors"
                />
                <button
                  type="button"
                  onClick={() => setShowPassword(!showPassword)}
                  className="absolute right-2.5 top-1/2 -translate-y-1/2 text-ink-faint hover:text-ink-primary transition-colors"
                  aria-label="Toggle password visibility"
                >
                  {showPassword ? <EyeOff size={15} /> : <Eye size={15} />}
                </button>
              </div>
            </div>

            <button
              id="login-button"
              type="button"
              onClick={handleLogin}
              disabled={loading}
              className="w-full mt-2 bg-accent hover:bg-accent-hover text-white font-semibold py-2.5 rounded-md text-sm transition-colors disabled:opacity-50 flex items-center justify-center"
            >
              {loading ? 'Signing in...' : 'Sign in'}
            </button>
          </div>

          <div className="mt-6 pt-4 border-t border-border-subtle text-center">
            <p className="text-xs text-ink-muted">
              New here?{' '}
              <Link
                to="/register"
                className="text-accent hover:underline font-semibold"
              >
                Create an account
              </Link>
            </p>
          </div>
        </div>
      </div>
    </div>
  );
};

export default Login;
