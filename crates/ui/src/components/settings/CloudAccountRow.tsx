import { MoreHorizontal, Pencil, RefreshCw, Trash2 } from "lucide-react";
import { CloudProviderName, ProviderCredentials } from "../../types";
import { PROVIDER_SETUP_GUIDES } from "../../constants/providerSetup";
import { useProviderCredentials } from "../../hooks/useProviderCredentials";
import { ProviderListRow } from "../accounts/ProviderListRow";
import { Button } from "../primitives/Button";
import { IconButton } from "../primitives/IconButton";
import { Menu, MenuDivider, MenuItem } from "../primitives/Menu";
import { Popover } from "../primitives/Popover";
import { Tag } from "../primitives/Tag";

interface CloudAccountRowProps {
  provider: CloudProviderName;
  isConnected: boolean;
  canVerify: boolean;
  onConnect: () => void;
  onVerify: () => void;
  onEdit: () => void;
  onDelete: () => void;
}

export function CloudAccountRow({
  provider,
  isConnected,
  canVerify,
  onConnect,
  onVerify,
  onEdit,
  onDelete,
}: CloudAccountRowProps) {
  const { credentials } = useProviderCredentials(provider, isConnected);
  const identity = credentials ? describeIdentity(credentials) : null;

  if (!isConnected) {
    return (
      <ProviderListRow
        provider={provider}
        description={PROVIDER_SETUP_GUIDES[provider].connectDescription}
        trailing={
          <Button variant="secondary" size="sm" onClick={onConnect}>
            Connect
          </Button>
        }
      />
    );
  }

  return (
    <ProviderListRow
      provider={provider}
      description={identity ?? "Connected"}
      badge={
        <Tag tone="success" dot>
          Connected
        </Tag>
      }
      trailing={
        <Popover
          width={220}
          trigger={
            <IconButton
              size="md"
              aria-label={`${PROVIDER_SETUP_GUIDES[provider].displayName} actions`}
            >
              <MoreHorizontal size={16} />
            </IconButton>
          }
        >
          {(close) => (
            <Menu>
              {canVerify && (
                <MenuItem
                  icon={<RefreshCw size={14} />}
                  onClick={() => {
                    close();
                    onVerify();
                  }}
                >
                  Verify permissions
                </MenuItem>
              )}
              <MenuItem
                icon={<Pencil size={14} />}
                onClick={() => {
                  close();
                  onEdit();
                }}
              >
                Edit credentials
              </MenuItem>
              <MenuDivider />
              <MenuItem
                tone="danger"
                icon={<Trash2 size={14} />}
                onClick={() => {
                  close();
                  onDelete();
                }}
              >
                Delete credentials
              </MenuItem>
            </Menu>
          )}
        </Popover>
      }
    />
  );
}

function describeIdentity(credentials: ProviderCredentials): string {
  switch (credentials.provider) {
    case CloudProviderName.Aws:
      return `Access key ${maskMiddle(credentials.accessKeyId)}`;
    case CloudProviderName.Oracle:
      return `Tenancy in ${credentials.region}`;
    case CloudProviderName.Gcp:
      return `Project ${credentials.projectId}`;
    case CloudProviderName.Azure:
      return `Subscription ${maskMiddle(credentials.subscriptionId)}`;
    default:
      return "Connected";
  }
}

function maskMiddle(value: string): string {
  if (value.length <= 8) {
    return value;
  }
  return `${value.slice(0, 4)}…${value.slice(-4)}`;
}
