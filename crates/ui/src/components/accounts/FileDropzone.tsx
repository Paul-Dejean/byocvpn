import { DragEvent, useRef, useState } from "react";
import { Icon } from "../primitives/Icon";
import { IconName } from "../../types/icons";
import { toAppError } from "../../lib/appError";
import { readTextFile } from "../../lib/readTextFile";
import { Link } from "../primitives/Link";
import { TextArea } from "../primitives/TextArea";
import { FileCard } from "./FileCard";

interface FileDropzoneProps {
  label: string;
  accept: string;
  value: string;
  onChange: (content: string) => void;
  onFileLoaded?: (content: string) => void;
  pastePlaceholder?: string | undefined;
  errorMessage?: string | undefined;
  alreadyConfigured?: boolean;
}

interface LoadedFile {
  name: string;
  size: number;
}

export function FileDropzone({
  label,
  accept,
  value,
  onChange,
  onFileLoaded,
  pastePlaceholder,
  errorMessage = "This file could not be read.",
  alreadyConfigured = false,
}: FileDropzoneProps) {
  const fileInputRef = useRef<HTMLInputElement>(null);
  const [loadedFile, setLoadedFile] = useState<LoadedFile | null>(null);
  const [isDragging, setIsDragging] = useState(false);
  const [failedFileName, setFailedFileName] = useState<string | null>(null);
  const [isPasting, setIsPasting] = useState(false);

  async function loadFile(file: File) {
    if (!matchesAccept(file.name, accept)) {
      setFailedFileName(file.name);
      setLoadedFile(null);
      return;
    }
    let content: string;
    try {
      content = await readTextFile(file);
    } catch (error) {
      setFailedFileName(file.name);
      setLoadedFile(null);
      console.error(`Could not read ${file.name}:`, toAppError(error).message);
      return;
    }
    setFailedFileName(null);
    setLoadedFile({ name: file.name, size: file.size });
    onChange(content);
    onFileLoaded?.(content);
  }

  function handleDrop(event: DragEvent<HTMLDivElement>) {
    event.preventDefault();
    setIsDragging(false);
    const file = event.dataTransfer.files[0];
    if (file) {
      void loadFile(file);
    }
  }

  function handleRemove() {
    setLoadedFile(null);
    setFailedFileName(null);
    onChange("");
  }

  const hasPastedValue = loadedFile === null && value.length > 0;

  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex items-center justify-between gap-3">
        <span className="text-body-sm font-medium text-fg-medium">{label}</span>
        {!loadedFile && !failedFileName && (
          <Link size="sm" onClick={() => setIsPasting((previous) => !previous)}>
            {isPasting ? "Upload a file instead" : "Paste instead"}
          </Link>
        )}
      </div>
      {loadedFile ? (
        <FileCard
          name={loadedFile.name}
          detail={`${formatFileSize(loadedFile.size)} · Stays on this device`}
          onRemove={handleRemove}
        />
      ) : failedFileName ? (
        <FileCard name={failedFileName} detail={errorMessage} hasError onRemove={handleRemove} />
      ) : isPasting || hasPastedValue ? (
        <TextArea value={value} onChange={onChange} placeholder={pastePlaceholder} mono rows={5} />
      ) : (
        <div
          onDragOver={(event) => {
            event.preventDefault();
            setIsDragging(true);
          }}
          onDragLeave={() => setIsDragging(false)}
          onDrop={handleDrop}
          className={`flex flex-col items-center rounded-xl border border-dashed px-4 py-6 text-center transition-colors ${
            isDragging
              ? "gap-1.5 border-bd-brand-moderate bg-bg-brand-faint"
              : "gap-2 border-bd-medium bg-bg-medium"
          }`}
        >
          <Icon
            name={IconName.UPLOAD}
            size={24}
            className={isDragging ? "text-icon-brand-medium" : "text-icon-medium"}
          />
          <div className="flex flex-col items-center gap-1">
            {isDragging ? (
              <span className="text-caption font-medium text-fg-brand-medium">
                Drop to add the file
              </span>
            ) : (
              <span className="flex items-center gap-1 text-caption font-medium text-fg-lighter">
                Drop your file here or
                <Link size="sm" onClick={() => fileInputRef.current?.click()}>
                  browse
                </Link>
              </span>
            )}
            <span className="text-caption text-fg-moderate">
              {alreadyConfigured
                ? "A key is already configured. Add a file to replace it."
                : "Stays on this device. Never uploaded."}
            </span>
          </div>
          <input
            ref={fileInputRef}
            type="file"
            accept={accept}
            onChange={(event) => {
              const file = event.target.files?.[0];
              event.target.value = "";
              if (file) {
                void loadFile(file);
              }
            }}
            className="hidden"
          />
        </div>
      )}
    </div>
  );
}

function matchesAccept(fileName: string, accept: string): boolean {
  const extensions = accept
    .split(",")
    .map((entry) => entry.trim().toLowerCase())
    .filter((entry) => entry.startsWith("."));
  if (extensions.length === 0) {
    return true;
  }
  const lowerName = fileName.toLowerCase();
  return extensions.some((extension) => lowerName.endsWith(extension));
}

function formatFileSize(bytes: number): string {
  if (bytes < 1024) {
    return `${bytes} B`;
  }
  return `${(bytes / 1024).toFixed(1)} KB`;
}
