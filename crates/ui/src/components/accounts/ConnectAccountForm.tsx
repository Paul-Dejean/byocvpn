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
    <div className="flex w-full flex-col">
      <SetupStep
        number={1}
        title={guide.createKeyTitle}
        description={guide.createKeyDescription}
        hasNextStep
      >
        <ul className="flex flex-col gap-2">
          {guide.createKeySteps.map((step) => (
            <li key={step} className="flex gap-2 text-caption text-fg-medium">
              <span aria-hidden="true" className="text-fg-moderate">
                •
              </span>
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
  hasNextStep?: boolean;
  children: React.ReactNode;
}

function SetupStep({ number, title, description, hasNextStep = false, children }: SetupStepProps) {
  return (
    <section className="flex gap-3">
      <div className="flex shrink-0 flex-col items-center gap-1">
        <StepNumber number={number} isActive />
        {hasNextStep && <span className="w-px flex-1 bg-bd-medium" aria-hidden="true" />}
      </div>
      <div className="flex min-w-0 flex-1 flex-col gap-4 pt-0.5 pb-6">
        <div className="flex flex-col gap-1">
          <h2 className="text-body-sm font-medium text-fg-lighter">{title}</h2>
          <p className="text-caption text-fg-medium">{description}</p>
        </div>
        {children}
      </div>
    </section>
  );
}
