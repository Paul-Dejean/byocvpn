import { useState } from "react";
import { Channel } from "@tauri-apps/api/core";
import { ProvisionAccountEvent, commands } from "../bindings";
import { isPermissionCheckUnavailable } from "../lib/permissions";
import { AppError, CloudProviderName, Permissions, ProviderCredentials } from "../types";
import { AccountSetupStage } from "../types/accountSetup";
import { useCredentials } from "./useCredentials";

const ProvisionEventKind = {
  Complete: "COMPLETE",
  Failed: "FAILED",
} as const satisfies Record<string, ProvisionAccountEvent["kind"]>;

export interface AccountSetupState {
  stage: AccountSetupStage;
  permissions: Permissions | null;
  isPermissionCheckSkipped: boolean;
  error: AppError | null;
}

const IDLE_STATE: AccountSetupState = {
  stage: AccountSetupStage.IDLE,
  permissions: null,
  isPermissionCheckSkipped: false,
  error: null,
};

export function useAccountSetup() {
  const [setupState, setSetupState] = useState<AccountSetupState>(IDLE_STATE);
  const { saveCredentials, deleteCredentials } = useCredentials();

  async function setUpAccount(
    credentials: ProviderCredentials,
    previousCredentials: ProviderCredentials | null = null,
  ) {
    const provider = credentials.provider;
    setSetupState({ ...IDLE_STATE, stage: AccountSetupStage.SETTING_UP });

    const saved = await saveCredentials(credentials);
    if (!saved) {
      setSetupState(IDLE_STATE);
      return;
    }

    const permissionResult = await commands.verifyPermissions(provider);
    const isPermissionCheckSkipped =
      permissionResult.status === "error" &&
      isPermissionCheckUnavailable(provider, permissionResult.error);
    if (permissionResult.status === "error" && !isPermissionCheckSkipped) {
      await abandonSetup(
        previousCredentials,
        provider,
        AccountSetupStage.FAILED,
        null,
        permissionResult.error,
      );
      return;
    }

    const permissions = permissionResult.status === "ok" ? permissionResult.data : null;
    if (permissions?.some((status) => !status.granted)) {
      await abandonSetup(
        previousCredentials,
        provider,
        AccountSetupStage.MISSING_PERMISSIONS,
        permissions,
        null,
      );
      return;
    }

    const provisionError = await runProvisioning(provider);
    if (provisionError) {
      await abandonSetup(
        previousCredentials,
        provider,
        AccountSetupStage.FAILED,
        null,
        provisionError,
      );
      return;
    }

    setSetupState({
      stage: AccountSetupStage.CONNECTED,
      permissions,
      isPermissionCheckSkipped,
      error: null,
    });
  }

  async function abandonSetup(
    previousCredentials: ProviderCredentials | null,
    provider: CloudProviderName,
    stage: AccountSetupStage,
    permissions: Permissions | null,
    error: AppError | null,
  ) {
    if (previousCredentials) {
      await saveCredentials(previousCredentials);
    } else {
      await deleteCredentials(provider);
    }
    setSetupState({ stage, permissions, isPermissionCheckSkipped: false, error });
  }

  function resetSetup() {
    setSetupState(IDLE_STATE);
  }

  return { setupState, setUpAccount, resetSetup };
}

function runProvisioning(provider: CloudProviderName): Promise<AppError | null> {
  return new Promise((resolve) => {
    const onEvent = new Channel<ProvisionAccountEvent>((event) => {
      if (event.kind === ProvisionEventKind.Complete) {
        resolve(null);
      }
      if (event.kind === ProvisionEventKind.Failed) {
        resolve(event.error);
      }
    });
    void commands.provisionAccount(provider, onEvent).then((result) => {
      if (result.status === "error") {
        resolve(result.error);
      }
    });
  });
}
