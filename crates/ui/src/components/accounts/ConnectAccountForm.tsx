import { useState } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { CloudProviderName } from "../../types";
import { PROVIDER_POLICIES, PROVIDER_SETUP_GUIDES } from "../../constants/providerSetup";
import { CollapsibleSection } from "../primitives/CollapsibleSection";
import { Link } from "../primitives/Link";
import { StepNumber } from "../primitives/StepNumber";
import { CredentialFormValues } from "./credentialFields";
import { CredentialsFields } from "./CredentialsFields";
import { PolicyBox } from "./PolicyBox";

interface ConnectAccountFormProps {
  provider: CloudProviderName;
  values: CredentialFormValues;
  onChange: (values: CredentialFormValues) => void;
}

export function ConnectAccountForm({ provider, values, onChange }: ConnectAccountFormProps) {
  const guide = PROVIDER_SETUP_GUIDES[provider];
  const policy = PROVIDER_POLICIES[provider];
  const [isPolicyOpen, setIsPolicyOpen] = useState(false);

  return (
    <div className="flex w-full max-w-180 flex-col gap-6">
      <SetupStep number={1} title={guide.createKeyTitle} description={guide.createKeyDescription}>
        <ul className="flex flex-col gap-1.5">
          {guide.createKeySteps.map((step) => (
            <li key={step} className="flex gap-2 text-caption text-fg-medium">
              <span aria-hidden="true">•</span>
              <span>{step}</span>
            </li>
          ))}
        </ul>
        <Link size="sm" external onClick={() => void openUrl(guide.consoleUrl)}>
          {guide.consoleLabel}
        </Link>
      </SetupStep>

      <SetupStep number={2} title={guide.detailsTitle} description={guide.detailsDescription}>
        <CredentialsFields
          provider={provider}
          values={values}
          configuredSecretKeys={[]}
          onChange={onChange}
        />
      </SetupStep>

      <CollapsibleSection
        title="Not an administrator? Add this policy"
        subtitle={`Admins can skip this. Otherwise, create it in ${guide.policyLocation}.`}
        isOpen={isPolicyOpen}
        onToggle={() => setIsPolicyOpen((previous) => !previous)}
      >
        <PolicyBox policy={policy} />
      </CollapsibleSection>
    </div>
  );
}

interface SetupStepProps {
  number: number;
  title: string;
  description: string;
  children: React.ReactNode;
}

function SetupStep({ number, title, description, children }: SetupStepProps) {
  return (
    <section className="flex gap-3">
      <StepNumber number={number} />
      <div className="flex min-w-0 flex-1 flex-col gap-3">
        <div className="flex flex-col gap-0.5">
          <h2 className="text-body-sm font-medium text-fg-lighter">{title}</h2>
          <p className="text-caption text-fg-moderate">{description}</p>
        </div>
        {children}
      </div>
    </section>
  );
}
