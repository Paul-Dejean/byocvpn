import { Server, Settings, Wallet } from "lucide-react";
import { version } from "../../../package.json";
import { useSidebarSummary } from "../../hooks/useSidebarSummary";
import { Page } from "../../types/pages";
import { IconTile } from "../primitives/IconTile";
import { NavItem } from "../primitives/NavItem";
import { Logo } from "./Logo";

export const SIDEBAR_WIDTH = 220;

interface SidebarProps {
  currentPage: Page;
  onNavigate: (page: Page) => void;
}

export function Sidebar({ currentPage, onNavigate }: SidebarProps) {
  const { serverCount, monthlyExpenses } = useSidebarSummary();

  return (
    <nav
      className="flex shrink-0 flex-col justify-between px-4 pt-6 pb-4"
      style={{ width: SIDEBAR_WIDTH }}
    >
      <div className="flex flex-col gap-6">
        <IconTile size="sm" className="text-fg-lighter">
          <Logo className="size-5" />
        </IconTile>

        <div className="flex flex-col gap-1">
          <NavItem
            icon={<Server size={16} />}
            label="Servers"
            value={serverCount}
            isActive={currentPage === Page.SERVERS}
            onClick={() => onNavigate(Page.SERVERS)}
          />
          <NavItem
            icon={<Wallet size={16} />}
            label="Expenses"
            value={monthlyExpenses}
            isActive={currentPage === Page.PRICING}
            onClick={() => onNavigate(Page.PRICING)}
          />
          <NavItem
            icon={<Settings size={16} />}
            label="Settings"
            isActive={currentPage === Page.SETTINGS || currentPage === Page.ADD_ACCOUNT}
            onClick={() => onNavigate(Page.SETTINGS)}
          />
        </div>
      </div>

      <span className="text-caption text-fg-moderate">{version}</span>
    </nav>
  );
}
