import { useState } from 'react';
import { Link } from 'react-router-dom';
import { User, Mail, Lock, Eye, EyeOff, Radio } from 'lucide-react';
import useAuth from '../hooks/useAuth';

const Register = () => {
  const [username, setUsername] = useState('');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [showPassword, setShowPassword] = useState(false);
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);
  const { registerUser } = useAuth();

  const handleRegister = async () => {
    if (!username || !email || !password) {
      setError('Please fill in all fields.');
      return;
    }
    if (password.length < 6) {
      setError('Password must contain at least 6 characters.');
      return;
    }
    setError('');
    setLoading(true);
    const result = await registerUser(username, email, password);
    if (!result.success) {
      setError(result.error || 'Failed to create account. Please try again.');
    }
    setLoading(false);
  };

  const handleKeyDown = (e) => {
    if (e.key === 'Enter') handleRegister();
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
            Built for teams that ship together.
          </h2>
          <p className="text-sm text-ink-muted leading-relaxed">
            Create your account to join team channels, collaborate in threads, and message teammates directly.
          </p>
          <div className="pt-4 border-t border-border-subtle grid grid-cols-3 gap-4 text-xs">
            <div>
              <p className="font-semibold text-ink-primary">Fast</p>
              <p className="text-ink-faint mt-0.5">Live Socket.io sync</p>
            </div>
            <div>
              <p className="font-semibold text-ink-primary">Focused</p>
              <p className="text-ink-faint mt-0.5">Clean 3-pane layout</p>
            </div>
            <div>
              <p className="font-semibold text-ink-primary">Adaptive</p>
              <p className="text-ink-faint mt-0.5">Light &amp; dark themes</p>
            </div>
          </div>
        </div>

        <p className="text-xs font-mono text-ink-faint">
          Nexus Workspace
        </p>
      </div>

      {/* Registration Form Pane */}
      <div className="flex items-center justify-center p-6 sm:p-10">
        <div className="w-full max-w-sm bg-surface border border-border-strong rounded-xl p-7 sm:p-8">
          <div className="flex flex-col items-start mb-7">
            <div className="lg:hidden flex items-center gap-2 mb-5">
              <div className="h-8 w-8 rounded-md bg-accent-faint border border-accent-border text-accent flex items-center justify-center">
                <Radio size={16} />
              </div>
              <span className="text-base font-semibold tracking-tight text-ink-primary">Nexus</span>
            </div>
            <h1 className="text-xl font-bold text-ink-primary tracking-tight">Create account</h1>
            <p className="text-xs text-ink-muted mt-1">
              Set up your profile to join the workspace.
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
                htmlFor="register-username"
                className="block text-xs font-medium text-ink-secondary mb-1.5"
              >
                Username
              </label>
              <div className="relative">
                <User size={15} className="absolute left-3 top-1/2 -translate-y-1/2 text-ink-faint" />
                <input
                  id="register-username"
                  type="text"
                  placeholder="alice"
                  value={username}
                  onChange={(e) => setUsername(e.target.value)}
                  onKeyDown={handleKeyDown}
                  className="w-full bg-input border border-border-strong rounded-lg pl-9 pr-3 py-2 text-sm text-ink-primary placeholder:text-ink-faint focus:outline-none focus:border-accent focus:ring-1 focus:ring-accent transition-colors"
                />
              </div>
            </div>

            <div>
              <label
                htmlFor="register-email"
                className="block text-xs font-medium text-ink-secondary mb-1.5"
              >
                Email address
              </label>
              <div className="relative">
                <Mail size={15} className="absolute left-3 top-1/2 -translate-y-1/2 text-ink-faint" />
                <input
                  id="register-email"
                  type="email"
                  placeholder="alice@domain.com"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  onKeyDown={handleKeyDown}
                  className="w-full bg-input border border-border-strong rounded-lg pl-9 pr-3 py-2 text-sm text-ink-primary placeholder:text-ink-faint focus:outline-none focus:border-accent focus:ring-1 focus:ring-accent transition-colors"
                />
              </div>
            </div>

            <div>
              <label
                htmlFor="register-password"
                className="block text-xs font-medium text-ink-secondary mb-1.5"
              >
                Password (6+ characters)
              </label>
              <div className="relative">
                <Lock size={15} className="absolute left-3 top-1/2 -translate-y-1/2 text-ink-faint" />
                <input
                  id="register-password"
                  type={showPassword ? 'text' : 'password'}
                  placeholder="Choose a strong password"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  onKeyDown={handleKeyDown}
                  className="w-full bg-input border border-border-strong rounded-lg pl-9 pr-9 py-2 text-sm text-ink-primary placeholder:text-ink-faint focus:outline-none focus:border-accent focus:ring-1 focus:ring-accent transition-colors"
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
              id="register-button"
              type="button"
              onClick={handleRegister}
              disabled={loading}
              className="w-full mt-2 bg-accent hover:bg-accent-hover text-white font-semibold py-2.5 rounded-md text-sm transition-colors disabled:opacity-50 flex items-center justify-center"
            >
              {loading ? 'Creating account...' : 'Create account'}
            </button>
          </div>

          <div className="mt-6 pt-4 border-t border-border-subtle text-center">
            <p className="text-xs text-ink-muted">
              Already have an account?{' '}
              <Link
                to="/login"
                className="text-accent hover:underline font-semibold"
              >
                Sign in
              </Link>
            </p>
          </div>
        </div>
      </div>
    </div>
  );
};

export default Register;
