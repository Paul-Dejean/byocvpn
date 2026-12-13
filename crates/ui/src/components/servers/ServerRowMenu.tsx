import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import { toast } from "react-hot-toast";
import { Instance } from "../../types";
import { IconButton } from "../primitives/IconButton";
import { Menu, MenuItem } from "../primitives/Menu";
import { Popover } from "../primitives/Popover";

const MENU_WIDTH = 232;

interface ServerRowMenuProps {
  instance: Instance;
  isTerminating: boolean;
  onTerminate: () => void;
}

export function ServerRowMenu({ instance, isTerminating, onTerminate }: ServerRowMenuProps) {
  async function onCopyIpAddress() {
    await navigator.clipboard.writeText(instance.publicIpV4);
    toast.success("IPv4 address copied");
  }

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
            icon={<Icon name={IconName.COPY} size={16} />}
            disabled={instance.publicIpV4.length === 0}
            onClick={() => {
              close();
              void onCopyIpAddress();
            }}
          >
            Copy IPv4 address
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
