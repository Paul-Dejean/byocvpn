import { useState } from "react";
import { PROVIDER_POLICIES } from "../../constants/providerSetup";
import { CloudProviderName } from "../../types";
import { Button } from "../primitives/Button";

const COPIED_LABEL_DURATION_MILLISECONDS = 2000;

interface CopyPolicyButtonProps {
  provider: CloudProviderName;
}

export function CopyPolicyButton({ provider }: CopyPolicyButtonProps) {
  const [copied, setCopied] = useState(false);

  async function handleCopyPolicy() {
    await navigator.clipboard.writeText(PROVIDER_POLICIES[provider].content);
    setCopied(true);
    setTimeout(() => setCopied(false), COPIED_LABEL_DURATION_MILLISECONDS);
  }

  return (
    <Button variant="ghost" size="md" onClick={handleCopyPolicy}>
      {copied ? "Copied" : "Copy IAM policy"}
    </Button>
  );
}
