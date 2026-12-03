import { useState } from "react";
import { CloudProviderName, InstanceState } from "../../types";
import { PROVIDER_SETUP_GUIDES } from "../../constants/providerSetup";
import { useVpnConnectionContext } from "../../contexts/VpnConnectionContext";
import { useCredentials } from "../../hooks/useCredentials";
import { useInstances } from "../../hooks/useInstances";
import { Banner } from "../primitives/Banner";
import { Button } from "../primitives/Button";
import { Modal, ModalFooter, ModalHeader } from "../primitives/Modal";

interface DeleteCredentialsModalProps {
  provider: CloudProviderName | null;
  onClose: () => void;
  onDeleted: (provider: CloudProviderName) => void;
}

const STOPPED_STATES = new Set<InstanceState>([InstanceState.Stopped, InstanceState.Stopping]);

export function DeleteCredentialsModal({
  provider,
  onClose,
  onDeleted,
}: DeleteCredentialsModalProps) {
  const { deleteCredentials } = useCredentials();
  const { instances, terminateInstance } = useInstances();
  const { vpnStatus, disconnectFromVpn } = useVpnConnectionContext();
  const [isDeleting, setIsDeleting] = useState(false);

  if (!provider) {
    return null;
  }

  const runningInstances = instances.filter(
    (instance) => instance.provider === provider && !STOPPED_STATES.has(instance.state),
  );
  const runningCount = runningInstances.length;
  const displayName = PROVIDER_SETUP_GUIDES[provider].displayName;

  async function handleConfirm() {
    if (!provider) {
      return;
    }
    setIsDeleting(true);
    const isConnectedToProvider =
      vpnStatus.state === "connected" && vpnStatus.instance?.provider === provider;
    if (isConnectedToProvider) {
      const didDisconnect = await disconnectFromVpn();
      if (!didDisconnect) {
        setIsDeleting(false);
        return;
      }
    }
    const results = await Promise.all(
      runningInstances.map((instance) =>
        terminateInstance(instance.id, instance.region, instance.provider),
      ),
    );
    if (results.some((result) => result.status === "error")) {
      setIsDeleting(false);
      return;
    }
    const deleted = await deleteCredentials(provider);
    setIsDeleting(false);
    if (deleted) {
      onDeleted(provider);
    }
  }

  return (
    <Modal isOpen onClose={onClose}>
      <ModalHeader
        title={`Delete ${displayName} credentials?`}
        subtitle="ByocVPN won't be able to create or manage servers on this account anymore."
      />
      {runningCount > 0 && (
        <Banner variant="warning">
          {runningCount === 1 ? "1 server is" : `${runningCount} servers are`} running on this
          account. They'll be stopped first so you're not billed for servers ByocVPN can no longer
          reach.
        </Banner>
      )}
      <ModalFooter>
        <Button variant="secondary" size="md" onClick={onClose} disabled={isDeleting}>
          Cancel
        </Button>
        <Button variant="danger" size="md" onClick={handleConfirm} loading={isDeleting}>
          {runningCount > 0 ? "Stop servers and delete" : "Delete"}
        </Button>
      </ModalFooter>
    </Modal>
  );
}
