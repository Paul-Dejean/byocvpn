import { useState } from "react";
import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import { Permissions } from "../../types";

interface PermissionsCardProps {
  permissions: Permissions;
}

export function PermissionsCard({ permissions }: PermissionsCardProps) {
  const [isGrantedOpen, setIsGrantedOpen] = useState(false);
  const missing = permissions.filter((status) => !status.granted);
  const granted = permissions.filter((status) => status.granted);

  return (
    <div className="flex flex-col gap-1.5 rounded-lg bg-bg-light p-3">
      <div className="flex items-center justify-between">
        <span className="text-caption font-medium text-fg-medium">Permissions</span>
        <span className="text-caption text-fg-moderate">
          {granted.length} of {permissions.length} granted
        </span>
      </div>
      {missing.map((status) => (
        <div key={status.permission} className="flex items-center gap-2">
          <Icon name={IconName.TIMES} size={16} className="shrink-0 text-icon-danger-medium" />
          <span className="text-caption text-fg-danger-medium">{status.permission}</span>
        </div>
      ))}
      {granted.length > 0 && (
        <>
          <button
            type="button"
            onClick={() => setIsGrantedOpen((previous) => !previous)}
            aria-expanded={isGrantedOpen}
            className={`flex items-center gap-2 text-left ${
              missing.length > 0 ? "border-t border-bd-lighter pt-2" : ""
            }`}
          >
            <Icon name={IconName.CHECK} size={16} className="shrink-0 text-icon-success-medium" />
            <span className="flex-1 text-caption font-medium text-fg-medium">
              {granted.length} {granted.length === 1 ? "permission" : "permissions"} granted
            </span>
            {isGrantedOpen ? (
              <Icon name={IconName.ANGLE_DOWN} size={16} className="shrink-0 text-icon-medium" />
            ) : (
              <Icon name={IconName.ANGLE_RIGHT} size={16} className="shrink-0 text-icon-medium" />
            )}
          </button>
          {isGrantedOpen && (
            <ul className="flex flex-col gap-1.5 pl-5">
              {granted.map((status) => (
                <li key={status.permission} className="flex items-center gap-2">
                  <Icon
                    name={IconName.CHECK}
                    size={16}
                    className="shrink-0 text-icon-success-medium"
                  />
                  <span className="text-caption text-fg-medium">{status.permission}</span>
                </li>
              ))}
            </ul>
          )}
        </>
      )}
    </div>
  );
}
