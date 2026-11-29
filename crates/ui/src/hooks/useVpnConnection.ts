import { useState, useEffect, type Dispatch, type SetStateAction } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { toast } from "react-hot-toast";
import { commands, events } from "../bindings";
import { AppError, Instance, VpnStatus } from "../types";
import { summarizeError } from "../lib/describeError";

const initialVpnStatus: VpnStatus = {
  state: "disconnected",
  instance: null,
  metrics: null,
  connectedAt: null,
  connectionError: null,
};

export function useVpnConnection() {
  const [vpnStatus, setVpnStatus] = useState<VpnStatus>(initialVpnStatus);
  const [isConnecting, setIsConnecting] = useState(false);
  const [isDisconnecting, setIsDisconnecting] = useState(false);
  const [error, setError] = useState<AppError | null>(null);

  function checkVpnStatus(): Promise<void> {
    return refreshVpnStatus(setVpnStatus);
  }

  useEffect(() => {
    void refreshVpnStatus(setVpnStatus);

    const unlistenPromise = events.vpnStatus.listen((event) => {
      setVpnStatus(event.payload);
      if (event.payload.connectionError) void refreshVpnStatus(setVpnStatus);
    });

    const unlistenFocusPromise = getCurrentWindow().onFocusChanged(({ payload: focused }) => {
      if (focused) void refreshVpnStatus(setVpnStatus);
    });

    return () => {
      void unlistenPromise.then((unlisten) => unlisten());
      void unlistenFocusPromise.then((unlisten) => unlisten());
    };
  }, []);

  const connectToVpn = async (selectedInstance: Instance) => {
    if (!selectedInstance) return;

    setIsConnecting(true);
    setError(null);

    if (vpnStatus.state === "connected") {
      const disconnectResult = await commands.disconnect();
      if (disconnectResult.status === "error") {
        setIsConnecting(false);
        setError(disconnectResult.error);
        toast.error(summarizeError(disconnectResult.error));
        return;
      }
    }

    const result = await commands.connect(
      selectedInstance.id,
      selectedInstance.region,
      selectedInstance.provider,
      selectedInstance.publicIpV4 || null,
      selectedInstance.publicIpV6 || null,
    );
    setIsConnecting(false);
    if (result.status === "error") {
      setError(result.error);
      console.error("Failed to connect to VPN:", result.error);
      toast.error(summarizeError(result.error));
      return;
    }
    console.debug("VPN connected:", result.data);
  };

  const reconnectToVpn = async () => {
    const droppedInstance = vpnStatus.instance;
    if (!droppedInstance) return;

    setIsConnecting(true);
    setError(null);

    const result = await commands.connect(
      droppedInstance.instanceId,
      droppedInstance.region,
      droppedInstance.provider,
      droppedInstance.publicIpV4,
      droppedInstance.publicIpV6,
    );
    setIsConnecting(false);
    if (result.status === "error") {
      setError(result.error);
      console.error("Failed to reconnect to VPN:", result.error);
      toast.error(summarizeError(result.error));
    }
  };

  const disconnectFromVpn = async (): Promise<boolean> => {
    setError(null);
    setIsDisconnecting(true);

    const result = await commands.disconnect();
    setIsDisconnecting(false);
    if (result.status === "error") {
      setError(result.error);
      toast.error(summarizeError(result.error));
      console.error("Failed to disconnect from VPN:", result.error);
      return false;
    }
    console.debug("VPN disconnected:", result.data);
    return true;
  };

  const clearError = () => {
    setError(null);
  };

  const isDaemonRunning = !vpnStatus.connectionError;

  return {
    vpnStatus,
    checkVpnStatus,
    isConnecting,
    isDisconnecting,
    isDaemonRunning,
    error,
    connectToVpn,
    reconnectToVpn,
    disconnectFromVpn,
    clearError,
  };
}

async function refreshVpnStatus(setVpnStatus: Dispatch<SetStateAction<VpnStatus>>): Promise<void> {
  const result = await commands.getVpnStatus();
  if (result.status === "error") {
    console.error("Failed to check VPN status:", result.error);
    return;
  }
  const status = result.data;
  setVpnStatus((current) => mergeVpnStatus(current, status));
  if (status.state === "connected") {
    const subscribeResult = await commands.subscribeToVpnStatus();
    if (subscribeResult.status === "error") {
      console.error("Failed to resume metrics stream:", subscribeResult.error);
    }
  }
}

function mergeVpnStatus(current: VpnStatus, status: VpnStatus): VpnStatus {
  if (current.connectionError && status.state === "disconnected" && !status.connectionError) {
    return current;
  }
  return status;
}
