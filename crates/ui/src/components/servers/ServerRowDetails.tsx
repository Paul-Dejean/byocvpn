import { CapacityMode, Instance } from "../../types";

interface ServerRowDetailsProps {
  instance: Instance;
  capacityMode: CapacityMode;
}

export function ServerRowDetails({ instance, capacityMode }: ServerRowDetailsProps) {
  const instanceType =
    capacityMode === CapacityMode.Spot ? `${instance.instanceType} · spot` : instance.instanceType;

  return (
    <dl className="grid grid-cols-2 gap-x-4 gap-y-3 border-t border-bd-medium pt-3">
      <Detail label="Instance ID" value={instance.id} />
      <Detail label="Instance type" value={instanceType} isText />
      <Detail label="Region" value={instance.region} />
      <Detail label="IPv4" value={instance.publicIpV4} />
      <Detail label="IPv6" value={instance.publicIpV6} isWide />
    </dl>
  );
}

interface DetailProps {
  label: string;
  value: string;
  isText?: boolean;
  isWide?: boolean;
}

function Detail({ label, value, isText = false, isWide = false }: DetailProps) {
  return (
    <div className={`flex min-w-0 flex-col gap-0.5 ${isWide ? "col-span-2" : ""}`}>
      <dt className="text-caption text-fg-medium">{label}</dt>
      <dd
        className={`truncate text-body-sm text-fg-lighter ${isText ? "font-medium" : "text-numeric"}`}
        title={value}
      >
        {value || "—"}
      </dd>
    </div>
  );
}
