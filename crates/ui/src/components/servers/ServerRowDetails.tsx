import { CapacityMode, Instance } from "../../types";

interface ServerRowDetailsProps {
  instance: Instance;
  capacityMode: CapacityMode;
}

export function ServerRowDetails({ instance, capacityMode }: ServerRowDetailsProps) {
  const instanceType =
    capacityMode === CapacityMode.Spot ? `${instance.instanceType} · spot` : instance.instanceType;

  return (
    <dl className="grid grid-cols-2 gap-x-6 gap-y-3 border-t border-bd-medium px-4 py-3">
      <Detail label="Instance ID" value={instance.id} />
      <Detail label="Instance type" value={instanceType} />
      <Detail label="Region" value={instance.region} />
      <Detail label="IPv4" value={instance.publicIpV4} />
      <Detail label="IPv6" value={instance.publicIpV6} />
    </dl>
  );
}

interface DetailProps {
  label: string;
  value: string;
}

function Detail({ label, value }: DetailProps) {
  return (
    <div className="flex min-w-0 flex-col gap-0.5">
      <dt className="text-caption text-fg-moderate">{label}</dt>
      <dd className="truncate text-body-sm text-fg-lighter" title={value}>
        {value || "—"}
      </dd>
    </div>
  );
}
