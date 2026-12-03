import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { Toaster } from "react-hot-toast";

import "./App.css";
import {
  ServersPage,
  MobileServersPage,
  SettingsPage,
  ExpensesPage,
  AddAccountPage,
} from "./pages";
import { AppFrame } from "./components/common/AppFrame";
import { ErrorBoundary } from "./components/common/ErrorBoundary";
import { LoadingPanel } from "./components/common/LoadingPanel";
import { MainLayout } from "./components/common/MainLayout";
import { ConnectAccountPanel } from "./components/servers/ConnectAccountPanel";
import { VpnConnectionProvider } from "./contexts/VpnConnectionContext";
import { DeploymentsProvider } from "./contexts/DeploymentsContext";
import { useAutoTerminatedInstanceListener } from "./hooks/useAutoTerminatedInstanceListener";
import { useIsMobileLayout } from "./hooks/useIsMobileLayout";
import { configuredProvidersQueryOptions } from "./queries/configuredProviders";
import { CloudProviderName } from "./types";
import { Page } from "./types/pages";
export { Page };

function App() {
  const [selectedPage, setSelectedPage] = useState<Page>(Page.SERVERS);
  const [addAccountProvider, setAddAccountProvider] = useState<CloudProviderName | null>(null);
  const [isAddingFirstAccount, setIsAddingFirstAccount] = useState(false);
  const [firstConnectedProvider, setFirstConnectedProvider] = useState<CloudProviderName | null>(
    null,
  );
  const { data: configuredProviders, isError: isConfiguredProvidersError } = useQuery(
    configuredProvidersQueryOptions,
  );
  useAutoTerminatedInstanceListener();
  const isMobileLayout = useIsMobileLayout();

  const isCheckingAccounts = configuredProviders === undefined && !isConfiguredProvidersError;
  const hasConfiguredProvider = configuredProviders !== undefined && configuredProviders.length > 0;
  const page = selectedPage;

  function openAddAccount(provider: CloudProviderName | null, isFirstAccount: boolean) {
    setAddAccountProvider(provider);
    setIsAddingFirstAccount(isFirstAccount);
    setSelectedPage(Page.ADD_ACCOUNT);
  }

  function handleAccountAdded() {
    if (isAddingFirstAccount) {
      setFirstConnectedProvider(addAccountProvider);
      setSelectedPage(Page.SERVERS);
      return;
    }
    setSelectedPage(Page.SETTINGS);
  }

  function handleAddAccountBack() {
    setSelectedPage(isAddingFirstAccount ? Page.SERVERS : Page.SETTINGS);
  }

  function renderPage() {
    if (isCheckingAccounts) {
      return <LoadingPanel message="Checking your cloud accounts…" />;
    }
    if (page === Page.ADD_ACCOUNT) {
      return (
        <AddAccountPage
          key={addAccountProvider ?? "select"}
          initialProvider={addAccountProvider}
          onNavigateBack={handleAddAccountBack}
          onAccountAdded={handleAccountAdded}
        />
      );
    }
    if (page === Page.SERVERS && !hasConfiguredProvider) {
      return (
        <ConnectAccountPanel onConnectProvider={(provider) => openAddAccount(provider, true)} />
      );
    }
    if (page === Page.SERVERS) {
      return isMobileLayout ? (
        <MobileServersPage />
      ) : (
        <ServersPage firstConnectedProvider={firstConnectedProvider} />
      );
    }
    if (page === Page.PRICING) {
      return <ExpensesPage />;
    }
    return <SettingsPage onNavigateToAddAccount={(provider) => openAddAccount(provider, false)} />;
  }

  return (
    <AppFrame>
      <Toaster
        position="bottom-center"
        toastOptions={{
          duration: 4000,
          style: {
            background: "var(--color-bg-medium)",
            color: "var(--color-fg-lighter)",
            border: "1px solid var(--color-bd-medium)",
            fontFamily: "var(--font-sans)",
            fontSize: "14px",
            lineHeight: "20px",
            borderRadius: "8px",
            padding: "12px",
          },
          success: {
            iconTheme: {
              primary: "var(--color-icon-success-medium)",
              secondary: "var(--color-bg-medium)",
            },
          },
          error: {
            iconTheme: {
              primary: "var(--color-icon-danger-medium)",
              secondary: "var(--color-bg-medium)",
            },
          },
        }}
      />

      <ErrorBoundary>
        <DeploymentsProvider>
          <VpnConnectionProvider>
            <MainLayout currentPage={page} onNavigate={setSelectedPage}>
              {renderPage()}
            </MainLayout>
          </VpnConnectionProvider>
        </DeploymentsProvider>
      </ErrorBoundary>
    </AppFrame>
  );
}

export default App;
