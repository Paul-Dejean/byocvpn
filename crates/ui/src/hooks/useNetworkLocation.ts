import { useEffect, useRef } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useVpnConnectionContext } from "../contexts/VpnConnectionContext";
import { networkLocationQueryOptions } from "../queries/networkLocation";
import { useLockdown } from "./useLockdown";

export function useNetworkLocation(isVpnConnected: boolean) {
  const queryClient = useQueryClient();
  const wasVpnConnected = useRef(isVpnConnected);
  const isLookupWithheld = useIsLookupWithheld();
  const { data, isLoading, isError } = useQuery({
    ...networkLocationQueryOptions,
    enabled: !isVpnConnected && !isLookupWithheld,
  });

  useEffect(() => {
    const hasJustDisconnected = wasVpnConnected.current && !isVpnConnected;
    wasVpnConnected.current = isVpnConnected;
    if (hasJustDisconnected) {
      void queryClient.invalidateQueries({
        queryKey: networkLocationQueryOptions.queryKey,
      });
    }
  }, [isVpnConnected, queryClient]);

  return {
    location: isLookupWithheld ? null : (data ?? null),
    isLoading,
    isError,
    isLookupWithheld,
  };
}

function useIsLookupWithheld(): boolean {
  const { vpnStatus } = useVpnConnectionContext();
  const { lockdownStatus, isLockdownStatusPending } = useLockdown();

  if (vpnStatus.state === "blocked") {
    return true;
  }
  if (vpnStatus.state === "connected") {
    return false;
  }
  return isLockdownStatusPending || lockdownStatus?.enabled === true;
}
