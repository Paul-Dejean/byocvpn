import { toast } from "react-hot-toast";
import { CapacityMode, Instance } from "../../types";
import { IconName } from "../../types/icons";
import { Icon } from "../primitives/Icon";

interface ServerRowDetailsProps {
  instance: Instance;
  capacityMode: CapacityMode;
}

export function ServerRowDetails({ instance, capacityMode }: ServerRowDetailsProps) {
  const instanceType =
    capacityMode === CapacityMode.Spot ? `${instance.instanceType} · spot` : instance.instanceType;

  return (
    <dl className="grid grid-cols-2 gap-x-4 gap-y-3 border-t border-bd-medium pt-3">
      <Detail label="Instance ID" value={instance.id} isCopyable />
      <Detail label="Instance type" value={instanceType} isText />
      <Detail label="Region" value={instance.region} isCopyable />
      <Detail label="IPv4" value={instance.publicIpV4} isCopyable />
      <Detail label="IPv6" value={instance.publicIpV6} isCopyable isWide />
    </dl>
  );
}

interface DetailProps {
  label: string;
  value: string;
  isText?: boolean;
  isWide?: boolean;
  isCopyable?: boolean;
}

function Detail({ label, value, isText = false, isWide = false, isCopyable = false }: DetailProps) {
  async function onCopyValue() {
    await navigator.clipboard.writeText(value);
    toast.success(`${label} copied`);
  }

  return (
    <div className={`flex min-w-0 flex-col gap-0.5 ${isWide ? "col-span-2" : ""}`}>
      <dt className="text-caption text-fg-medium">{label}</dt>
      <dd className="flex min-w-0 items-center gap-1">
        <span
          className={`truncate text-body-sm text-fg-lighter ${isText ? "font-medium" : "text-numeric"}`}
          title={value}
        >
          {value || "—"}
        </span>
        {isCopyable && value.length > 0 && (
          <button
            type="button"
            aria-label={`Copy ${label}`}
            onClick={() => void onCopyValue()}
            className="flex shrink-0 rounded-xs text-icon-moderate transition-colors hover:text-icon-lighter focus-visible:shadow-focus focus-visible:outline-none"
          >
            <Icon name={IconName.COPY} size={14} />
          </button>
        )}
      </dd>
    </div>
  );
}
