import { useQuery } from "@tanstack/react-query";
import { openUrl } from "@tauri-apps/plugin-opener";
import { PROVIDER_METADATA } from "../../constants/providers";
import { buildInstanceConsoleUrl } from "../../lib/instanceConsoleUrl";
import { providerIdentityQueryOptions } from "../../queries/providerIdentity";
import { Instance } from "../../types";
import { IconName } from "../../types/icons";
import { Icon } from "../primitives/Icon";
import { IconButton } from "../primitives/IconButton";
import { Menu, MenuItem } from "../primitives/Menu";
import { Popover } from "../primitives/Popover";

const MENU_WIDTH = 236;

interface ServerRowMenuProps {
  instance: Instance;
  isTerminating: boolean;
  onTerminate: () => void;
}

export function ServerRowMenu({ instance, isTerminating, onTerminate }: ServerRowMenuProps) {
  const { data: identity } = useQuery(providerIdentityQueryOptions(instance.provider));
  const consoleUrl = buildInstanceConsoleUrl(instance, identity?.accountId ?? null);

  return (
    <Popover
      align="end"
      width={MENU_WIDTH}
      trigger={
        <IconButton size="md" aria-label="Server actions" disabled={isTerminating}>
          <Icon name={IconName.ELLIPSIS_VERTICAL} size={16} />
        </IconButton>
      }
    >
      {(close) => (
        <Menu>
          <MenuItem
            icon={<Icon name={IconName.EXTERNAL_LINK} size={16} />}
            disabled={consoleUrl === null}
            onClick={() => {
              close();
              if (consoleUrl !== null) {
                void openUrl(consoleUrl);
              }
            }}
          >
            Open in {PROVIDER_METADATA[instance.provider].shortLabel} console
          </MenuItem>
          <MenuItem
            icon={<Icon name={IconName.TRASH} size={16} />}
            tone="danger"
            onClick={() => {
              close();
              onTerminate();
            }}
          >
            Delete server
          </MenuItem>
        </Menu>
      )}
    </Popover>
  );
}
