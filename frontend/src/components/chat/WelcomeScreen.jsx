import { Radio, Menu } from 'lucide-react';

const WelcomeScreen = ({ onToggleSidebar }) => {
  return (
    <div className="flex-1 flex flex-col items-center justify-center bg-canvas p-6 text-center select-none">
      <div className="h-12 w-12 rounded-xl bg-accent-faint border border-accent-border text-accent flex items-center justify-center mb-4">
        <Radio size={22} />
      </div>
      <h2 className="text-lg font-semibold text-ink-primary tracking-tight mb-1.5">
        Welcome to Nexus
      </h2>
      <p className="text-sm text-ink-muted max-w-sm leading-relaxed mb-4">
        Select a channel from the sidebar or start a direct message with a teammate.
      </p>
      {onToggleSidebar && (
        <button
          type="button"
          onClick={onToggleSidebar}
          className="md:hidden inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-border-strong bg-surface text-ink-primary hover:border-accent text-xs font-medium transition-colors"
        >
          <Menu size={14} />
          Open channels &amp; DMs
        </button>
      )}
    </div>
  );
};

export default WelcomeScreen;
