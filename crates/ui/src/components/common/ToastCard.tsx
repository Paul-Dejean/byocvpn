import { ReactNode } from "react";
import { IconName } from "../../types/icons";
import { ToastTone } from "../../types/toast";
import { Icon } from "../primitives/Icon";

interface ToastCardProps {
  tone: ToastTone;
  isVisible: boolean;
  onDismiss: () => void;
  children: ReactNode;
}

const TONE_ICONS: Record<ToastTone, IconName> = {
  [ToastTone.SUCCESS]: IconName.CHECK_CIRCLE,
  [ToastTone.DANGER]: IconName.EXCLAMATION_CIRCLE,
  [ToastTone.WARNING]: IconName.EXCLAMATION_TRIANGLE,
  [ToastTone.INFO]: IconName.INFO_CIRCLE,
};

const TONE_ICON_CLASSES: Record<ToastTone, string> = {
  [ToastTone.SUCCESS]: "text-icon-success-medium",
  [ToastTone.DANGER]: "text-icon-danger-medium",
  [ToastTone.WARNING]: "text-icon-warning-medium",
  [ToastTone.INFO]: "text-icon-brand-medium",
};

export function ToastCard({ tone, isVisible, onDismiss, children }: ToastCardProps) {
  return (
    <div
      data-tone={tone}
      className={`flex items-center gap-2 rounded-lg border border-bd-medium bg-bg-medium p-3 transition-opacity ${isVisible ? "opacity-100" : "opacity-0"}`}
    >
      <div className="flex items-center gap-1">
        <Icon name={TONE_ICONS[tone]} size={20} className={TONE_ICON_CLASSES[tone]} />
        <span className="text-body-sm text-fg-lighter">{children}</span>
      </div>
      <button
        type="button"
        aria-label="Dismiss"
        onClick={onDismiss}
        className="flex shrink-0 text-icon-moderate transition-colors hover:text-icon-lighter"
      >
        <Icon name={IconName.CLOSE} size={20} />
      </button>
    </div>
  );
}
