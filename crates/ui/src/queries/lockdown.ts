import { queryOptions } from "@tanstack/react-query";
import { LockdownStatus, commands } from "../bindings";

export const lockdownStatusQueryOptions = queryOptions({
  queryKey: ["lockdown-status"],
  queryFn: fetchLockdownStatus,
  staleTime: 0,
  retry: false,
});

function fetchLockdownStatus(): Promise<LockdownStatus> {
  return commands.getLockdownStatus();
}
