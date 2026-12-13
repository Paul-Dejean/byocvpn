import { useState } from "react";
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
    <div className="flex flex-col rounded-xl border border-bd-lighter bg-bg-bolder">
      <div className="flex items-center gap-2 border-b border-bd-lighter py-2 pr-2 pl-3">
        <span className="min-w-0 flex-1 truncate text-caption font-medium text-fg-medium">
          {policy.filename}
        </span>
        <div className="flex shrink-0 items-center gap-1">
          <Button variant="outline" size="sm" onClick={handleCopy}>
            {copied ? "Copied" : "Copy"}
          </Button>
          <Button variant="outline" size="sm" onClick={handleDownload}>
            Download
          </Button>
        </div>
      </div>
      <pre className="overflow-x-auto p-3 font-sans text-caption text-fg-lighter">
        {policy.content}
      </pre>
    </div>
  );
}
