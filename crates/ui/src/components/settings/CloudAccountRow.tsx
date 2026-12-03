import { MoreHorizontal, Pencil, RefreshCw, Trash2 } from "lucide-react";
import { useQuery } from "@tanstack/react-query";
import { CloudProviderName } from "../../types";
import { PROVIDER_SETUP_GUIDES } from "../../constants/providerSetup";
import { describeAccountIdentity } from "../../lib/accountIdentity";
import { providerIdentityQueryOptions } from "../../queries/providerIdentity";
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
  const { data: identity } = useQuery({
    ...providerIdentityQueryOptions(provider),
    enabled: isConnected,
  });
  const description = identity ? describeAccountIdentity(provider, identity) : "Connected";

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
      description={description}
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
