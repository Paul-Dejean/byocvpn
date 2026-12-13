import { CircleAlert, File, X } from "lucide-react";
import { IconButton } from "../primitives/IconButton";

interface FileCardProps {
  name: string;
  detail: string;
  hasError?: boolean;
  onRemove: () => void;
}

export function FileCard({ name, detail, hasError = false, onRemove }: FileCardProps) {
  return (
    <div
      className={`flex items-center gap-2 rounded-xl border py-2 pr-2 pl-3 ${
        hasError ? "border-bd-danger-moderate bg-bg-moderate" : "border-bd-lighter bg-bg-light"
      }`}
    >
      {hasError ? (
        <CircleAlert size={24} className="shrink-0 text-icon-danger-medium" />
      ) : (
        <File size={32} strokeWidth={1.5} className="shrink-0 text-icon-moderate" />
      )}
      <div className="flex min-w-0 flex-1 flex-col">
        <span className="truncate text-caption font-medium text-fg-lighter">{name}</span>
        <span
          className={`truncate text-caption ${hasError ? "text-fg-danger-medium" : "text-fg-moderate"}`}
        >
          {detail}
        </span>
      </div>
      <IconButton size="sm" onClick={onRemove} aria-label="Remove file">
        <X size={16} />
      </IconButton>
    </div>
  );
}
