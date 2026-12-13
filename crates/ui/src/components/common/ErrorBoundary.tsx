import { Component, ReactNode } from "react";
import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import { Button } from "../primitives/Button";

interface ErrorBoundaryProps {
  children: ReactNode;
}

interface ErrorBoundaryState {
  hasError: boolean;
  error: Error | null;
}

export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  constructor(props: ErrorBoundaryProps) {
    super(props);
    this.state = { hasError: false, error: null };
  }

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return { hasError: true, error };
  }

  override componentDidCatch(error: Error, errorInfo: React.ErrorInfo) {
    console.error("ErrorBoundary caught an error:", error, errorInfo);
  }

  handleReset = () => {
    this.setState({ hasError: false, error: null });
  };

  handleReload = () => {
    window.location.reload();
  };

  override render() {
    if (this.state.hasError) {
      return (
        <div className="flex h-full items-center justify-center p-6">
          <div className="flex w-full max-w-md flex-col gap-4 rounded-xl border border-bd-danger-lighter bg-bg-moderate p-6">
            <div className="flex items-center gap-3">
              <div className="flex size-9 shrink-0 items-center justify-center rounded-lg bg-bg-danger-faint">
                <Icon
                  name={IconName.EXCLAMATION_TRIANGLE}
                  size={16}
                  className="text-fg-danger-medium"
                />
              </div>
              <h1 className="text-body-sm font-medium text-fg-lighter">Something went wrong</h1>
            </div>

            <p className="text-body-sm text-fg-medium">
              The application encountered an unexpected error. This has been logged for
              investigation.
            </p>

            {this.state.error && (
              <details className="flex flex-col gap-2">
                <summary className="cursor-pointer text-caption text-fg-medium hover:text-fg-lighter">
                  Technical details
                </summary>
                <div className="max-h-40 overflow-auto rounded-lg border border-bd-medium bg-bg-strong p-3 font-mono text-caption text-fg-danger-medium">
                  <p className="font-semibold">{this.state.error.name}</p>
                  <p className="text-fg-medium">{this.state.error.message}</p>
                  {this.state.error.stack && (
                    <pre className="pt-2 text-fg-moderate">{this.state.error.stack}</pre>
                  )}
                </div>
              </details>
            )}

            <div className="flex gap-3">
              <Button variant="primary" size="lg" onClick={this.handleReset} className="flex-1">
                Try again
              </Button>
              <Button variant="secondary" size="lg" onClick={this.handleReload} className="flex-1">
                Reload app
              </Button>
            </div>
          </div>
        </div>
      );
    }

    return this.props.children;
  }
}
