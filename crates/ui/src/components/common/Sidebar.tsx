import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import { version } from "../../../package.json";
import { useSidebarSummary } from "../../hooks/useSidebarSummary";
import { Page } from "../../types/pages";
import { NavItem } from "../primitives/NavItem";
import { Logo } from "./Logo";

export const SIDEBAR_WIDTH = 216;

interface SidebarProps {
  currentPage: Page;
  onNavigate: (page: Page) => void;
}

export function Sidebar({ currentPage, onNavigate }: SidebarProps) {
  const { serverCount, monthlyExpenses } = useSidebarSummary();

  return (
    <nav
      className="-ml-1 flex shrink-0 flex-col justify-between rounded-lg px-3 pt-6 pb-4"
      style={{ width: SIDEBAR_WIDTH }}
    >
      <div className="flex flex-col gap-4">
        <Logo className="size-8 text-fg-lighter" />

        <div className="flex flex-col gap-3">
          <NavItem
            icon={<Icon name={IconName.SERVER} size={16} />}
            label="Servers"
            value={serverCount}
            isActive={currentPage === Page.SERVERS}
            onClick={() => onNavigate(Page.SERVERS)}
          />
          <NavItem
            icon={<Icon name={IconName.MONEYBAG} size={16} />}
            label="Expenses"
            value={monthlyExpenses}
            isActive={currentPage === Page.PRICING}
            onClick={() => onNavigate(Page.PRICING)}
          />
          <NavItem
            icon={<Icon name={IconName.COG} size={16} />}
            label="Settings"
            isActive={currentPage === Page.SETTINGS || currentPage === Page.ADD_ACCOUNT}
            onClick={() => onNavigate(Page.SETTINGS)}
          />
        </div>
      </div>

      <span className="text-body-sm text-fg-medium">{version}</span>
    </nav>
  );
}
