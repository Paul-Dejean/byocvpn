import { useState } from "react";
import { Check, Copy, Download } from "lucide-react";
import { save } from "@tauri-apps/plugin-dialog";
import { toast } from "react-hot-toast";
import { commands } from "../../bindings";
import { ProviderPolicy } from "../../constants/providerSetup";
import { summarizeError } from "../../lib/describeError";
import { fromPromise } from "../../lib/result";
import { Button } from "../primitives/Button";

interface PolicyBoxProps {
  policy: ProviderPolicy;
}

export function PolicyBox({ policy }: PolicyBoxProps) {
  const [copied, setCopied] = useState(false);

  async function handleCopy() {
    await navigator.clipboard.writeText(policy.content);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  }

  async function handleDownload() {
    const dialogResult = await fromPromise(save({ defaultPath: policy.filename }));
    if (dialogResult.status === "error") {
      toast.error(dialogResult.error);
      return;
    }
    const savePath = dialogResult.data;
    if (!savePath) {
      return;
    }
    const saveResult = await commands.saveFile(savePath, policy.content);
    if (saveResult.status === "error") {
      toast.error(summarizeError(saveResult.error));
    }
  }

  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-center justify-between gap-3">
        <span className="font-mono text-caption text-fg-medium">{policy.filename}</span>
        <div className="flex items-center gap-2">
          <Button
            variant="secondary"
            size="sm"
            onClick={handleCopy}
            icon={
              copied ? <Check size={12} className="text-fg-success-moderate" /> : <Copy size={12} />
            }
          >
            {copied ? "Copied" : "Copy"}
          </Button>
          <Button
            variant="secondary"
            size="sm"
            onClick={handleDownload}
            icon={<Download size={12} />}
          >
            Download
          </Button>
        </div>
      </div>
      <pre className="max-h-64 overflow-auto rounded-lg bg-bg-strong p-3 font-mono text-caption leading-relaxed text-fg-medium">
        {policy.content}
      </pre>
    </div>
  );
}
