import { useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "react-hot-toast";
import { commands } from "../bindings";
import { summarizeError } from "../lib/describeError";
import { lockdownStatusQueryOptions } from "../queries/lockdown";

export function useLockdown() {
  const queryClient = useQueryClient();
  const { data: lockdownStatus, isPending } = useQuery(lockdownStatusQueryOptions);

  async function setLockdownEnabled(enabled: boolean): Promise<void> {
    const result = await commands.setLockdown(enabled);
    if (result.status === "error") {
      toast.error(summarizeError(result.error));
    }
    await queryClient.invalidateQueries({ queryKey: lockdownStatusQueryOptions.queryKey });
  }

  return {
    lockdownStatus: lockdownStatus ?? null,
    isLockdownStatusPending: isPending,
    setLockdownEnabled,
    openSystemVpnSettings,
  };
}

async function openSystemVpnSettings(): Promise<void> {
  const result = await commands.openSystemVpnSettings();
  if (result.status === "error") {
    toast.error(summarizeError(result.error));
  }
}
